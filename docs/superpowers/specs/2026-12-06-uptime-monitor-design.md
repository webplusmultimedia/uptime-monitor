# Moniteur de disponibilité — conception V1

Date : 2026-12-06 · Projet : `devopcode-rust` (Laravel for Rust 0.2, Inertia + React + TypeScript + Tailwind)

## Intention

Construire un moniteur de disponibilité multi-comptes : chaque utilisateur enregistre des URL, l'app les vérifie à intervalle régulier, garde l'historique, affiche l'état en temps réel et alerte par mail quand un site tombe ou revient.

Pourquoi : c'est le projet d'apprentissage du Rust et de Laravel for Rust de l'utilisateur (qui débute en Rust). Il doit être assez consistant pour couvrir le framework (auth, modèles et relations, policies, scheduler, queue Redis, client HTTP, mails, temps réel, tests), et réellement utile au quotidien (surveiller ses propres sites).

## Objectifs (V1)

1. **Comptes** : inscription ouverte (nom, email, mot de passe), vérification de l'email obligatoire avant de créer des moniteurs, connexion avec « se souvenir de moi », mot de passe oublié, déconnexion.
2. **Moniteurs** (CRUD) : nom, URL, intervalle (1, 5 ou 15 min), code HTTP attendu (optionnel ; par défaut tout 2xx/3xx), actif/en pause. Un utilisateur ne voit et ne modifie que ses moniteurs, garanti par une policy.
3. **Vérifications** : requête GET, timeout 10 s ; on enregistre en ligne/hors ligne, code HTTP, temps de réponse (ms), message d'erreur.
4. **Incidents** : ouverts après 2 échecs consécutifs, fermés à la première vérification réussie ; on garde début, fin, durée, cause (dernière erreur ou code reçu).
5. **Alertes mail** : à l'ouverture (« X est hors ligne ») et à la fermeture (« X est revenu après 12 min ») d'un incident, à l'adresse du propriétaire.
6. **Affichage** :
   - liste des moniteurs avec statut actuel (en ligne / hors ligne / en pause / jamais vérifié), dernier temps de réponse ;
   - page d'un moniteur : graphique des temps de réponse, disponibilité sur 24 h / 7 j / 30 j, liste des incidents.
7. **Temps réel** : statuts et nouvelles vérifications se mettent à jour à l'écran sans recharger (Reverb).
8. **Rétention** : suppression automatique des vérifications de plus de 30 jours (les incidents sont conservés).
9. **Nettoyage** : la page d'accueil de démo du starter disparaît (voir « Contraintes »).

## Non-objectifs (V1)

Reportés en V2 ou plus : déploiement en production (et ses protections, voir « Décisions »), page de statut publique, vérification de mot-clé dans la page, alerte d'expiration du certificat HTTPS, autres canaux (Slack, SMS), équipes et partage de moniteurs entre comptes, méthodes HTTP autres que GET, en-têtes ou authentification personnalisés, vérifications depuis plusieurs régions, API publique.

## Anti-objectifs

- Des fausses alertes : un simple raté réseau ne doit pas déclencher de mail (d'où les 2 échecs consécutifs).
- Qu'un utilisateur voie ou modifie les moniteurs d'un autre, même en forgeant une URL.
- Des abstractions spéculatives (repositories, couches de services génériques) : le code doit rester lisible pour un débutant en Rust et suivre les conventions d'`AGENTS.md`.
- Une vérification lente ou bloquée qui retarde toutes les autres.

## Contraintes

- **Stack existante** : Laravel for Rust 0.2 (features `database-sqlite`, `redis`, `sqs`), SQLite en WAL, queue/cache/sessions sur Redis (lerd-redis, bases 2/3), Inertia v3 + React 19 + Tailwind 4, Vite Plus. Consulter la doc installée (`~/.cargo/registry/src/index.crates.io-*/laravel-rust-0.2.0/docs/`) et les skills `.agents/skills/` avant d'écrire du code ; ne jamais deviner une API depuis Laravel PHP.
- **Environnement lerd** : l'app tourne en host-proxy (`npm run dev` = serveur + queue + Vite) ; le scheduler est le worker lerd `schedule` (actuellement arrêté, à relancer) ; Reverb est le worker `reverb` de la définition lerd `laravel-rust` (proxy `/app`, port `REVERB_SERVER_PORT`, 8080 par défaut). Mailpit tourne dans lerd (`lerd-mailpit`) pour recevoir les mails en dev.
- **Starter actuel** : pas de pages d'auth ; modèle `User` et migration `users`/`sessions` présents ; garde de session déjà enregistré dans `src/app.rs`. `.env` : `MAIL_MAILER=log`, `BROADCAST_CONNECTION=log`, clés Reverb vides — à configurer.
- **Page d'accueil à retirer** : `resources/js/pages/Welcome.tsx`, `resources/js/welcome/` (terrain WebGPU), handler `welcome`, test `tests/welcome.rs`, et la dépendance `vgpu`/`@vgpu/wgsl` plus sa config dans `vite.config.ts` si plus rien ne l'utilise. `/` redirige vers le tableau de bord (connecté) ou la connexion (invité).
- **Git** : l'utilisateur travaille sur `dev`, ouvre lui-même les PR ; pas de commit sans demande explicite, demander la branche avant de toucher au code.

## Approches considérées

| | Approche | Pour | Contre |
|---|---|---|---|
| **A (retenue)** | Le scheduler, chaque minute, sélectionne les moniteurs dus (`next_check_at <= now`, actifs), avance leur échéance et dispatch un job `CheckMonitor` par moniteur sur la queue Redis ; le job fait la requête, enregistre, gère l'incident, l'alerte et la diffusion. | Schéma Laravel classique ; chaque pièce testable isolément ; retries et échecs de la queue ; réutilise le scheduler et la queue déjà configurés. | Un job par vérification (négligeable à cette échelle). |
| B | Un workflow durable par moniteur (boucle vérifier → dormir). | Élégant, montre une fonction avancée. | Abstrait pour un débutant, plus dur à déboguer, cycle de vie à gérer à la pause/suppression. |
| C | Une tâche planifiée qui vérifie tout en parallèle sans queue. | Moins de pièces. | Perd la queue et ses retries ; une vérification lente retarde le lot. |

Choisi par l'utilisateur : **A**, pour la lisibilité, la testabilité et la réutilisation du scheduler et de la queue.

## Décisions prises avec l'utilisateur

- Multi-comptes avec inscription ouverte et vérification d'email (pas d'équipes).
- Contenu des vérifications V1 : GET + intervalle réglable (1/5/15 min) + code attendu ; mot-clé et certificat en V2.
- Incident après 2 échecs consécutifs ; mail à l'ouverture et à la fermeture ; mail seul canal.
- Affichage : liste + page détail (graphique, disponibilité 24 h/7 j/30 j, incidents) ; **temps réel en V1** ; page publique en V2.
- Approche A.
- **V1 locale uniquement** (lerd) : pas de déploiement, pas de protections anti-abus ; on peut surveiller des sites `.test`. **Avant toute mise en ligne (V2)** : bloquer les adresses internes (localhost, réseaux privés, métadonnées cloud) en production, limiter les inscriptions et le nombre de moniteurs par compte, configurer queue/scheduler/Reverb/mailer de production.

## Choix de l'assistant (à corriger si besoin)

- **Base** : on reste sur SQLite (WAL). Ordre de grandeur : 1 vérif/min × 30 j ≈ 43 000 lignes par moniteur, suffisant pour quelques dizaines de moniteurs ; index sur `(monitor_id, checked_at)`.
- **Rétention** : 30 jours, tâche planifiée quotidienne.
- **Graphiques** : Recharts côté React.
- **Temps réel** : Reverb + canal privé par utilisateur (autorisé dans `src/routes/channels.rs`) ; côté React, Inertia live props ou Echo selon ce que la doc `broadcasting.md`/`inertia.md` rend le plus simple.
- **Mails en dev** : `MAIL_MAILER` vers Mailpit (lerd).
- **Statut « en ligne »** : sans code attendu, les redirections sont suivies et la réponse finale doit être 200–399. Avec un code attendu, les redirections ne sont **pas** suivies et la première réponse doit avoir exactement ce code (ce qui permet d'attendre un 301).
- **Disponibilité 24 h / 7 j / 30 j** : part des vérifications réussies sur la période (`réussies / total`), en ignorant les périodes de pause (il n'y a pas de vérification pendant une pause). « Aucune donnée » si aucune vérification sur la période.
- **Début d'un incident** : l'heure de la **première** vérification échouée de la série (pas celle de la deuxième, qui déclenche l'ouverture). La durée dans le mail de retour part de là.
- **Pause** : `status = paused`, compteur d'échecs remis à 0, incident ouvert fermé **sans mail**, plus aucune vérification.
- **Reprise** : `status = pending`, `next_check_at = maintenant` (vérifiée à la minute suivante).
- **Modification de l'URL ou du code attendu** : même remise à zéro que la reprise (compteur à 0, incident ouvert fermé sans mail, `status = pending`, vérification immédiate) ; modifier seulement le nom ou l'intervalle ne touche pas à l'état.

## Modèle de données (proposition)

- `monitors` : `id`, `user_id` (FK, index), `name`, `url`, `interval_minutes` (1/5/15), `expected_status` (nullable), `is_active`, `status` (`up`/`down`/`pending`/`paused`), `consecutive_failures`, `last_checked_at`, `next_check_at` (index), timestamps.
- `checks` : `id`, `monitor_id` (FK), `is_up`, `status_code` (nullable), `response_time_ms` (nullable), `error` (nullable), `checked_at` ; index `(monitor_id, checked_at)`.
- `incidents` : `id`, `monitor_id` (FK), `started_at`, `resolved_at` (nullable), `cause` ; index `(monitor_id, started_at)`.

Suppression d'un moniteur : ses vérifications et incidents sont supprimés avec lui (cascade).

## Flux d'une vérification

1. Tâche planifiée (chaque minute) : moniteurs actifs avec `next_check_at <= now` → `next_check_at = now + intervalle`, dispatch `CheckMonitor(monitor_id)`.
2. Job `CheckMonitor` : recharge le moniteur (ignorer s'il a été supprimé ou mis en pause), GET avec timeout 10 s, crée la ligne `checks`.
3. Échec : `consecutive_failures += 1` ; à 2 et sans incident ouvert → ouvrir l'incident, passer `status = down`, mail « hors ligne ».
4. Succès : `consecutive_failures = 0`, `status = up` ; si incident ouvert → le fermer, mail « revenu après X ».
5. Diffuser l'événement temps réel (nouvelle vérification / changement de statut) sur le canal privé du propriétaire.

## Tests attendus

Tests HTTP de fonctionnalité avec fakes du framework (HTTP, mail, queue) : inscription/connexion/vérification, CRUD et isolation entre utilisateurs (403/404 sur le moniteur d'un autre), tâche de dispatch (seuls les moniteurs dus et actifs), job `CheckMonitor` (succès, échec, code attendu, timeout, ouverture après 2 échecs, fermeture + mail, pas de double incident), calcul de disponibilité, rétention, autorisation du canal privé.

## Laissé au constructeur

Mise en page et style des écrans (Tailwind, sobre), découpage exact des handlers et des modules, nom des événements, format des mails, choix précis Echo vs live props, détails de configuration Reverb dans `.env` et `.lerd.yaml`, ordre des étapes du plan (suggestion : auth → CRUD → vérifications → incidents et mails → tableau de bord et graphiques → temps réel → rétention).
