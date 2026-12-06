# Moniteur de disponibilité — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Moniteur de disponibilité multi-comptes (V1 locale) : comptes, moniteurs, vérifications planifiées, incidents + mails, tableau de bord avec graphiques, temps réel.

**Architecture:** Approche A du spec : une tâche planifiée chaque minute dispatch un job `CheckMonitor` par moniteur dû sur la queue Redis ; le job vérifie, enregistre, gère l'incident, envoie les mails et diffuse un événement. Pages Inertia + React ; temps réel via live props Inertia sur Reverb.

**Tech Stack:** Laravel for Rust 0.2 (SQLite, Redis), Inertia v3 + React 19 + TypeScript + Tailwind 4, Recharts, Laravel Echo (Reverb).

**Spec:** `docs/superpowers/specs/2026-12-06-uptime-monitor-design.md`

## Global Constraints

- Avant chaque API framework : lire le guide installé (`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`) et le skill `.agents/skills/` du domaine. Ne jamais deviner depuis Laravel PHP.
- Conventions `AGENTS.md` : handlers CRUD (`index/create/store/show/edit/update/destroy`), sous-ressources au lieu de verbes, modèle + policy + factory dans `src/models/<model>.rs`, pas de couche d'abstraction spéculative, commentaires rares.
- Tout nouveau module déclaré dans `src/lib.rs` / `mod.rs` (sinon jobs, commandes et tâches ne sont pas découverts).
- Heure via `laravel::now()` ; durées `5.minutes()` ; tests de temps avec `app.travel(...)`.
- Isolation : moniteur d'un autre utilisateur → **404** (pas 403).
- Intervalles autorisés : **1, 5, 15** minutes. Timeout HTTP : **10 s**. Incident après **2** échecs consécutifs. Rétention des vérifications : **30 jours**.
- En ligne : sans code attendu → redirections suivies, réponse finale **200–399** ; avec code attendu → redirections **non** suivies, code exactement égal.
- Disponibilité = vérifications réussies / total sur la fenêtre (24 h, 7 j, 30 j) ; `null` (« aucune donnée ») si aucune vérification.
- Début d'incident = `checked_at` de la **première** vérification échouée de la série.
- Git : branche `dev`. **Une PR par étape** : à la fin de chaque étape, s'arrêter, faire valider et ne committer que sur demande de l'utilisateur (il ouvre lui-même les PR). Pas de push.
- Vérification de fin d'étape : `cargo test`, `cargo clippy --all-targets` (0 warning), `cargo fmt --check`, `npm run types:check`, `npm run check`, et contrôle manuel dans le navigateur sur `https://devopcode-rust.test`.

## Review Focus

1. **URL invalide ou injoignable** (DNS inexistant, refus de connexion, TLS invalide sur un `.test`) → vérification enregistrée hors ligne avec `error` lisible, jamais un job en échec en boucle. Test : Task 3.2.
2. **Moniteur supprimé ou mis en pause entre le dispatch et l'exécution du job** → le job se termine sans rien écrire. Test : Task 3.2.
3. **Double tick du scheduler / job rejoué** → pas de deuxième incident ouvert ni de deuxième mail « hors ligne ». Test : Task 4.1.
4. **Réponse lente au-delà de 10 s** → hors ligne avec erreur de timeout, sans bloquer les autres moniteurs (un job par moniteur). Test : Task 3.2.
5. **Accès direct par URL à un moniteur d'un autre compte** (show, edit, update, destroy, pause, page détail, canal privé) → 404 / refus. Tests : Tasks 2.1, 2.2, 6.1.

---

## Étape 1 — Comptes (PR 1)

### Task 1.1 : Retirer la page de démo, poser le layout et l'accueil

**Files:**
- Delete: `resources/js/pages/Welcome.tsx`, `resources/js/welcome/`, `src/http/handlers/welcome.rs`, `tests/welcome.rs`
- Modify: `vite.config.ts` (retirer le plugin/config `vgpu`), `package.json` (retirer `vgpu`, `@vgpu/wgsl`), `src/http/handlers/mod.rs`, `src/routes/web.rs`
- Create: `resources/js/layouts/AppLayout.tsx` (barre : nom de l'app, lien « Moniteurs », nom de l'utilisateur, déconnexion), `resources/js/layouts/GuestLayout.tsx` (carte centrée)
- Create: `src/http/handlers/home.rs` — `pub async fn show(auth: Auth<User>) -> laravel::Result<Redirect>` : redirige vers `monitors::index` si connecté, sinon vers la connexion.
- Test: `tests/home.rs`
- Ordre : la route de connexion (`sessions::create`) vient de la Task 1.2 ; implémenter le retrait du Welcome et les layouts ici, mais faire passer les tests de `home` après la Task 1.2.

- [ ] Test `guests_visiting_home_are_sent_to_login` : `GET /` sans auth → `assert_redirect_to(route!(sessions::create)?)`.
- [ ] Test `users_visiting_home_are_sent_to_monitors` : avec `acting_as(&user)` → redirection vers `/monitors` (en étape 1, `monitors::index` est une page vide « Aucun moniteur » marquée `#[laravel::auth::page(home)]` et protégée par l'auth).
- [ ] Lancer `cargo test home` → FAIL ; implémenter ; → PASS.
- [ ] `npm install` après retrait des dépendances, `npm run types:check` → OK.

### Task 1.2 : Inscription, connexion, déconnexion

Guides : `authentication.md` (Marking pages, Logging users in, Throttling, Remembering users, Protecting routes, Pages for guests only, Logging out), `hashing.md`, `rate-limiting.md`.

**Files:**
- Create: `src/http/handlers/registrations.rs` — `create` (`#[laravel::auth::page]` non nécessaire), `store(Valid(input): Valid<NewRegistration>)` : crée l'utilisateur, envoie le lien de vérification (Task 1.3), connecte, redirige vers `monitors::index`.
  - `NewRegistration` (`#[validate(anyone)]`) : `name` required, max 255 ; `email` required, email, max 255, `unique(User::email)` ; `password` required, min 8, confirmed.
- Create: `src/http/handlers/sessions.rs` — `create` (`#[laravel::auth::page(login)]`), `store(Valid<NewSession>)` (email, password, `remember: bool`) avec limitation des tentatives, `destroy` (déconnexion → redirection vers connexion).
- Create: `resources/js/pages/auth/Register.tsx`, `resources/js/pages/auth/Login.tsx` (Inertia `<Form>`, erreurs par champ, case « Se souvenir de moi »).
- Modify: `src/routes/web.rs` (groupe invités : register/login ; groupe authentifié : logout, monitors), `src/http/middleware/handle_inertia_requests.rs` (partager `auth.user` = `{ id, name, email }` ou `null`).
- Test: `tests/registrations.rs`, `tests/sessions.rs`

- [ ] Tests inscription : `users_can_register` (redirection, ligne `users`, connecté), `registration_requires_valid_fields` (email invalide, mot de passe < 8, confirmation différente → erreurs sur le champ), `email_must_be_unique`, `logged_in_users_cannot_see_register`.
- [ ] Tests session : `users_can_log_in`, `wrong_password_is_rejected` (erreur sur `email`, invité), `login_is_throttled` (après N échecs → erreur de limitation), `users_can_log_out`, `guests_are_redirected_from_monitors_to_login`.
- [ ] FAIL → implémenter → PASS.

### Task 1.3 : Vérification d'email et mot de passe oublié, mails vers Mailpit

Guides : `verification.md`, `passwords.md`, `mail.md` (configuration SMTP).

**Files:**
- Create: `src/http/handlers/email_verifications.rs` — `show` (`verification_notice`), `store` (`verify_email`), et `src/http/handlers/verification_resends.rs` — `store` (renvoyer le lien, limité).
- Create: `src/http/handlers/password_reset_links.rs` (`create`, `store`) et `src/http/handlers/password_resets.rs` (`create` = `#[laravel::auth::page(reset_password)]`, `store`).
- Create: pages `auth/VerifyEmail.tsx`, `auth/ForgotPassword.tsx`, `auth/ResetPassword.tsx`.
- Modify: `src/routes/web.rs` : les routes moniteurs exigent un email vérifié (`RequireVerifiedEmail`) ; `.env` : `MAIL_MAILER=smtp`, hôte/port Mailpit de lerd (lire `lerd service env mailpit` ou `mcp lerd service env`), `MAIL_FROM_ADDRESS=monitor@devopcode-rust.test`, `APP_NAME=Devopcode Monitor`. Ne pas modifier `.env.example`.
- Test: `tests/email_verifications.rs`, `tests/password_resets.rs`

- [ ] Tests : `registration_sends_verification_mail` (fake mail), `unverified_users_are_sent_to_notice` (sur `/monitors`), `verification_link_marks_email_verified`, `verification_link_can_be_resent`, `reset_link_is_sent_for_known_email`, `unknown_email_gets_same_response` (pas de fuite d'existence), `password_can_be_reset_with_valid_token`.
- [ ] FAIL → implémenter → PASS.
- [ ] Contrôle manuel : inscription dans le navigateur, mail reçu dans Mailpit, lien de vérification, connexion/déconnexion, mot de passe oublié.
- [ ] **Fin d'étape 1** : vérifications globales, puis s'arrêter pour validation et commit/PR.

---

## Étape 2 — Moniteurs (PR 2)

### Task 2.1 : Modèle, migration, policy, factory

**Files:**
- Create: `database/migrations/<horodatage>_create_monitors_table.rs` — colonnes du spec : `id`, `user_id` (`foreign_id().constrained().cascade_on_delete()`), `name`, `url` (text), `interval_minutes` (entier, défaut 5), `expected_status` (nullable), `is_active` (défaut true), `status` (string, défaut `pending`), `consecutive_failures` (défaut 0), `last_checked_at` (nullable), `last_response_time_ms` (nullable), `next_check_at` (nullable, index), timestamps ; index `(is_active, next_check_at)`.
- Create: `src/models/monitor.rs` :
  - `Monitor` (`#[model]`, `#[belongs_to] user`) ;
  - `enum MonitorStatus { Pending, Up, Down, Paused }` stocké en string (voir `models.md` pour les enums) ;
  - `MonitorPolicy` : `view`, `update`, `delete` → `user.id == monitor.user_id` ;
  - `MonitorFactory` avec états `down()`, `paused()`, `due()` (`next_check_at` dans le passé).
- Modify: `src/models/mod.rs`, `src/models/user.rs` (`#[has_many] monitors`).
- Test: `tests/monitors.rs` (partagé avec 2.2)

- [ ] Migration : `cargo run -- migrate` OK.

### Task 2.2 : CRUD et pause

**Files:**
- Create: `src/http/handlers/monitors.rs` : `index`, `create`, `store`, `show`, `edit`, `update`, `destroy`.
  - `MonitorInput` (`#[laravel::input(fills = Monitor)]`, `#[validate(authenticated)]`) : `name` required max 100 ; `url` required, url, schéma http/https, max 2048 ; `interval_minutes` required, in(1, 5, 15) ; `expected_status: Option<u16>` entre 100 et 599.
  - `store` : `status = Pending`, `next_check_at = now` ; redirige vers `show`.
  - `update` : si `url` ou `expected_status` change → remise à zéro (voir Task 4.2 pour la fermeture d'incident ; en étape 2 : `consecutive_failures = 0`, `status = Pending`, `next_check_at = now`).
  - Toute action sur un moniteur d'un autre utilisateur → 404 (charger via `user.monitors()` ou policy + 404).
- Create: `src/http/handlers/monitor_pauses.rs` : `store` (pause : `is_active = false`, `status = Paused`, `consecutive_failures = 0`) et `destroy` (reprise : `is_active = true`, `status = Pending`, `next_check_at = now`).
- Create: pages `monitors/Index.tsx` (tableau : nom, URL, statut, dernier temps de réponse, état vide), `monitors/Create.tsx`, `monitors/Edit.tsx` (formulaire partagé `resources/js/components/MonitorForm.tsx`), `monitors/Show.tsx` (en-tête, boutons pause/reprise, modifier, supprimer avec confirmation).
- Test: `tests/monitors.rs`, `tests/monitor_pauses.rs`

- [ ] Tests : `users_see_only_their_monitors`, `users_can_create_a_monitor` (ligne en base, `status = pending`, `next_check_at` ≈ now), `monitor_validation` (URL `ftp://…`, intervalle 7, code 99 → erreurs), `users_can_update_their_monitor`, `changing_url_resets_state`, `changing_name_keeps_state`, `users_can_delete_their_monitor`, `other_users_monitor_returns_404` (show, edit, update, destroy, pause), `users_can_pause_and_resume`.
- [ ] FAIL → implémenter → PASS.
- [ ] **Fin d'étape 2** : vérifications globales, contrôle navigateur, s'arrêter pour validation et commit/PR.

---

## Étape 3 — Vérifications (PR 3)

### Task 3.1 : Table `checks` et modèle

**Files:**
- Create: migration `create_checks_table` : `id`, `monitor_id` (FK cascade), `is_up` (bool), `status_code` (nullable), `response_time_ms` (nullable), `error` (text nullable), `checked_at` ; index `(monitor_id, checked_at)`.
- Create: `src/models/check.rs` — `Check` (`#[belongs_to] monitor`) + `CheckFactory` (états `up()`, `down()`, `at(Timestamp)`).
- Modify: `src/models/monitor.rs` (`#[has_many] checks`), `src/models/mod.rs`.

### Task 3.2 : Job `CheckMonitor`

Guides : `queues.md`, `http-client.md` (Timeouts, Error handling, Dedicated clients / Transport options pour la politique de redirection, Testing → Faking responses).

**Files:**
- Create: `src/jobs/mod.rs`, `src/jobs/check_monitor.rs` — `#[derive(Queueable)] pub struct CheckMonitor { pub monitor_id: u64 }`, `handle` :
  1. recharger le moniteur ; absent ou `is_active == false` → `Ok(())` sans rien écrire ;
  2. `probe(&monitor) -> Probe { is_up, status_code: Option<u16>, response_time_ms: Option<u32>, error: Option<String> }` (fonction privée dans le même fichier) : GET, timeout 10 s ; sans `expected_status` → client par défaut (redirections suivies), en ligne si 200–399 ; avec `expected_status` → client dédié sans redirection, en ligne si code égal ; toute erreur réseau/timeout/TLS → hors ligne avec message court ;
  3. enregistrer la `Check` (`checked_at = now`), mettre à jour `last_checked_at`, `last_response_time_ms`, `consecutive_failures`, `status` (`Up` si réussi ; `Down` seulement à partir de 2 échecs, sinon statut inchangé) ;
  4. ne jamais renvoyer d'erreur pour un échec HTTP (pas de retry en boucle) ; seules les erreurs base de données remontent.
- Modify: `src/lib.rs` (`pub mod jobs;`).
- Test: `tests/check_monitor_job.rs` (fake HTTP client)

- [ ] Tests : `successful_check_records_up`, `server_error_records_down_with_code`, `connection_error_records_down_with_message`, `timeout_records_down` (fake qui dépasse / erreur de timeout selon ce que le fake permet), `expected_status_must_match_exactly` (attendu 301, reçu 301 → up ; reçu 200 → down), `first_failure_keeps_status_second_sets_down`, `success_resets_failures`, `deleted_or_paused_monitor_is_skipped` (aucune ligne `checks`).
- [ ] FAIL → implémenter → PASS.

### Task 3.3 : Dispatch planifié et rétention

Guides : `scheduling.md`, `queues.md` (dispatch).

**Files:**
- Create: `src/actions/mod.rs`, `src/actions/monitors.rs` :
  - `pub async fn dispatch_due_checks() -> laravel::Result<usize>` : moniteurs `is_active` avec `next_check_at <= now` ; pour chacun `next_check_at = now + interval_minutes`, dispatch `CheckMonitor` ; renvoie le nombre.
  - `pub async fn prune_old_checks() -> laravel::Result<u64>` : supprime les `checks` avec `checked_at < now - 30 jours`.
- Modify: `src/console/mod.rs` : `everyMinute` → `dispatch_due_checks`, quotidien → `prune_old_checks` ; retirer la tâche de démo `inspire` (et `src/console/inspire.rs`).
- Modify: `src/lib.rs` (`pub mod actions;`).
- Test: `tests/dispatch_due_checks.rs`, `tests/prune_old_checks.rs`

- [ ] Tests : `only_active_due_monitors_are_dispatched` (fake queue : dû+actif → poussé ; pas dû, en pause → non), `next_check_at_advances_by_interval`, `second_run_in_same_minute_dispatches_nothing`, `checks_older_than_30_days_are_pruned` (`app.travel`).
- [ ] FAIL → implémenter → PASS.
- [ ] Relancer le worker lerd `schedule` (`lerd worker start schedule`) ; contrôle : un moniteur vers `https://devopcode-rust.test/up` passe « en ligne » en ≤ 1 min, un vers `http://127.0.0.1:9` passe « hors ligne » après 2 vérifications.
- [ ] **Fin d'étape 3** : vérifications globales, s'arrêter pour validation et commit/PR.

---

## Étape 4 — Incidents et alertes (PR 4)

### Task 4.1 : Incidents dans le job

**Files:**
- Create: migration `create_incidents_table` : `id`, `monitor_id` (FK cascade), `started_at`, `resolved_at` (nullable), `cause` (text) ; index `(monitor_id, started_at)`.
- Create: `src/models/incident.rs` — `Incident` + `IncidentFactory` (états `open()`, `resolved()`), méthode `duration(&self) -> Option<Duration>`.
- Create: `src/mail/mod.rs`, `src/mail/monitor_down.rs` (`MonitorDown { monitor_id, incident_id }`), `src/mail/monitor_recovered.rs` (`MonitorRecovered { monitor_id, incident_id }`) — sujets : « {nom} est hors ligne » / « {nom} est de nouveau en ligne (après {durée}) » ; corps : URL, cause, heure de début, lien vers la page du moniteur. Guide : `mail.md`.
- Modify: `src/jobs/check_monitor.rs` : à la 2ᵉ défaillance consécutive **et** sans incident ouvert → créer l'incident (`started_at` = `checked_at` de la 1ʳᵉ vérification échouée de la série, `cause` = erreur ou « HTTP {code} »), mettre en file `MonitorDown` au propriétaire ; à un succès avec incident ouvert → `resolved_at = now`, mettre en file `MonitorRecovered`.
- Modify: `src/lib.rs` (`pub mod mail;`), `src/models/monitor.rs` (`#[has_many] incidents`).
- Test: `tests/check_monitor_job.rs` (complété), `tests/incidents.rs` si besoin.

- [ ] Tests : `incident_opens_on_second_failure_and_mails_owner` (fake mail, `assert_queued_where` sur l'adresse du propriétaire), `incident_starts_at_first_failure`, `third_failure_does_not_open_another_incident_nor_mail`, `success_resolves_incident_and_mails_recovery`, `single_failure_then_success_sends_nothing`.
- [ ] FAIL → implémenter → PASS.

### Task 4.2 : Pause et modification ferment l'incident sans mail

**Files:**
- Create: `src/actions/monitors.rs` : `pub async fn reset_state(monitor: &mut Monitor, status: MonitorStatus) -> laravel::Result<()>` : ferme l'incident ouvert (`resolved_at = now`) sans mail, `consecutive_failures = 0`, applique `status` ; utilisé par `monitor_pauses::store` (statut `Paused`), `monitor_pauses::destroy` et `monitors::update` sur changement d'URL/code (statut `Pending`, `next_check_at = now`).
- Test: `tests/monitor_pauses.rs`, `tests/monitors.rs` (complétés)

- [ ] Tests : `pausing_closes_open_incident_without_mail`, `changing_url_closes_open_incident_without_mail`.
- [ ] FAIL → implémenter → PASS.
- [ ] Contrôle manuel : moniteur vers un port fermé → mail « hors ligne » dans Mailpit ; corriger l'URL vers un site en ligne via un moniteur distinct → mail de retour.
- [ ] **Fin d'étape 4** : vérifications globales, s'arrêter pour validation et commit/PR.

---

## Étape 5 — Tableau de bord (PR 5)

### Task 5.1 : Disponibilité et données de la page détail

**Files:**
- Modify: `src/models/monitor.rs` : `pub async fn uptime(&self, window: Duration) -> laravel::Result<Option<f64>>` (pourcentage 0–100 arrondi à 2 décimales, `None` sans vérification).
- Modify: `src/http/handlers/monitors.rs` : `show` passe `monitor`, `uptime` (`{ day, week, month }`), `checks` (dernières 24 h, `checked_at` + `response_time_ms` + `is_up`, ordre chronologique), `incidents` (20 derniers, plus récent d'abord, avec durée) ; `index` affiche `last_response_time_ms` (colonne du moniteur, pas de requête par ligne).
- Test: `tests/monitor_uptime.rs`, `tests/monitors.rs`

- [ ] Tests : `uptime_is_share_of_successful_checks` (3 up + 1 down sur 24 h → 75.0), `uptime_ignores_checks_outside_window`, `uptime_is_none_without_checks`, `show_page_has_uptime_checks_and_incidents` (`assert_inertia().component("monitors/Show").has(...)`).
- [ ] FAIL → implémenter → PASS.

### Task 5.2 : Graphiques et affichage

**Files:**
- Modify: `package.json` : ajouter `recharts`.
- Create: `resources/js/components/ResponseTimeChart.tsx` (courbe des temps de réponse 24 h, points hors ligne en rouge), `resources/js/components/StatusBadge.tsx` (en ligne vert, hors ligne rouge, en pause gris, en attente ambre).
- Modify: `monitors/Show.tsx` (trois tuiles de disponibilité, graphique, liste des incidents avec début/fin/durée/cause), `monitors/Index.tsx` (badge + dernier temps de réponse).

- [ ] `npm run types:check` et `npm run check` OK ; contrôle navigateur avec quelques heures de données (laisser tourner, ou seeder local `database/seeders` si utile).
- [ ] **Fin d'étape 5** : vérifications globales, s'arrêter pour validation et commit/PR.

---

## Étape 6 — Temps réel (PR 6)

Guides : `broadcasting.md` (Configuration, Authorizing subscriptions, Installing Echo, Testing), `websockets.md`, `inertia.md#live-props`.

### Task 6.1 : Événement diffusé et canal privé

**Files:**
- Create: `src/events/mod.rs` (ou fichier existant) : `#[derive(Event)] #[event(broadcast(private = "users.{user_id}.monitors"))] pub struct MonitorChecked { pub user_id: u64, pub monitor_id: u64 }`.
- Modify: `src/jobs/check_monitor.rs` : dispatch `MonitorChecked` après chaque vérification enregistrée.
- Modify: `src/routes/channels.rs` : `users.{user_id}.monitors` autorisé seulement si `user.id == user_id`.
- Test: `tests/check_monitor_job.rs` (fake broadcast/event), `tests/channels.rs`

- [ ] Tests : `check_broadcasts_monitor_checked_to_owner_channel`, `users_can_join_only_their_monitor_channel` (POST `/broadcasting/auth` : propre canal → 200 ; autre utilisateur → refusé).
- [ ] FAIL → implémenter → PASS.

### Task 6.2 : Live props et client Echo

**Files:**
- Modify: `package.json` : `@inertiajs/react` et `@inertiajs/vite` en `^3.11` minimum (requis par les live props ; installé : 3.8.0), ajouter `laravel-echo`, `@laravel/echo-react`, `pusher-js` (selon `broadcasting.md#installing-echo`).
- Modify: `resources/js/app.tsx` : `configureEcho({ broadcaster: 'reverb', namespace: false })` + `live: echo()`.
- Modify: `src/http/handlers/monitors.rs` : dans `index` et `show`, les props de données (liste, statut, checks, uptime, incidents) deviennent `.live(inertia::on_channel::<MonitorChecked>(Channel::private(format!("users.{}.monitors", user.id))?))` avec `.throttle(2.seconds())`.
- Modify: `.env` : `BROADCAST_CONNECTION=reverb`, `REVERB_APP_ID/KEY/SECRET` générés, `REVERB_HOST`/`PORT`/`SCHEME` alignés sur le proxy lerd `/app` du worker `reverb` (HTTPS via `devopcode-rust.test`), variables `VITE_REVERB_*` pour le client. Ne pas modifier `.env.example`.
- Modify: `.lerd.yaml` : ajouter `reverb` aux workers (via `lerd worker start reverb`).

- [ ] Test : `index_props_are_live` si `assert_inertia` expose les live props (sinon couvert par 6.1).
- [ ] Contrôle navigateur : deux onglets ouverts sur la liste ; un moniteur change de statut → mise à jour sans rechargement ; console sans erreur de connexion WebSocket ; un second compte ne reçoit rien.
- [ ] **Fin d'étape 6** : vérifications globales, s'arrêter pour validation et commit/PR.
