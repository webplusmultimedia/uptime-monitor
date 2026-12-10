# Barres de disponibilité 24 h — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Remplacer la carte « Disponibilité 24 h » par 24 barres horaires dont la couleur reflète la proportion de checks réussis.

**Architecture:** Un helper `Monitor::availability()` agrège en Rust les checks des 24 dernières heures alignées sur l'heure UTC et les incidents qui chevauchent la fenêtre ; la page `show` l'expose en prop lazy + live, et un composant React purement présentationnel dessine les barres.

**Tech Stack:** Laravel for Rust 0.3, Inertia v3 + React 19 + TypeScript + Tailwind 4, SQLite.

**Spec:** `docs/superpowers/specs/2026-12-09-uptime-bars-design.md`

## Global Constraints

- Exactement 24 barres, chacune une heure UTC, la dernière étant l'heure en cours (partielle).
- Barème : aucun check → gris `zinc-200` ; ≥ 99 % → `emerald-500` ; ≥ 95 % → `lime-500` ; ≥ 85 % → `amber-400` ; ≥ 50 % → `orange-500` ; < 50 % → `red-500`.
- Aucune migration, aucune dépendance nouvelle, aucune heure UTC affichée.
- Libellés et résumé en français.
- Contrat de prop : `availability = { bars: [{ start, checks, up }], incidents, down_seconds }`, lazy + live comme les autres props de `show`.
- Vérification : `cargo test`, `cargo clippy --all-targets`, `npm run types:check`, `npm run build`.

## Review Focus

- Un check horodaté dans le futur (dérive d'horloge, donnée sale) ne doit pas sortir du tableau de barres ni faire paniquer : il est ramené à la dernière barre. Test dans la tâche 1.
- Un check exactement sur une borne horaire doit être compté une seule fois, dans l'heure qui commence. Test dans la tâche 1.
- Un incident ouvert avant la fenêtre ou résolu après doit être tronqué à `[début de fenêtre, maintenant]`, et un incident qui chevauche la fenêtre doit être compté. Test dans la tâche 1.
- Un incident incohérent (`resolved_at < started_at`) doit donner une durée 0, jamais négative. Test dans la tâche 1.
- Une fenêtre sans aucun check doit produire 24 barres à 0 et un résumé 0/0, sans division par zéro à l'affichage. Test serveur dans la tâche 1 ; garde `checks === 0` dans la tâche 3.

---

### Task 1: Disponibilité horaire côté modèle

**Files:**
- Create: `tests/monitor_availability.rs`
- Modify: `src/models/monitor.rs`
- Modify: `src/models/mod.rs`

**Interfaces:**
- Consumes: `Monitor`, `Check`, `Incident`, `laravel::now()`, `Timestamp`.
- Produces : `Monitor::availability(&self) -> laravel::Result<Availability>` ;
  `Availability { bars: Vec<AvailabilityBar>, incidents: usize, down_seconds: i64 }` ;
  `AvailabilityBar { start: Timestamp, checks: i64, up: i64 }`, types exportés depuis `app::models`.

- [ ] **Step 1: Écrire les tests qui échouent**

Créer `tests/monitor_availability.rs` :

```rust
use app::models::{Check, Incident, Monitor};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(value: &str) -> Timestamp {
    value.parse().expect("RFC 3339 timestamp")
}

#[laravel::test]
async fn availability_buckets_checks_by_utc_hour(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;

    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T12:10:00Z"))
        .count(2)
        .create()
        .await?;
    Check::factory()
        .down()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T12:20:00Z"))
        .create()
        .await?;
    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T11:30:00Z"))
        .create()
        .await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.bars.len(), 24);
    assert_eq!(availability.bars[0].start, at("2026-12-08T13:00:00Z"));
    assert_eq!(availability.bars[1].checks, 0);
    assert_eq!(availability.bars[22].checks, 1);
    assert_eq!(availability.bars[22].up, 1);
    assert_eq!(availability.bars[23].checks, 3);
    assert_eq!(availability.bars[23].up, 2);
    assert_eq!(availability.incidents, 0);
    assert_eq!(availability.down_seconds, 0);

    Ok(())
}

#[laravel::test]
async fn availability_clamps_boundary_and_future_checks(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;

    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T12:00:00Z"))
        .create()
        .await?;
    Check::factory()
        .down()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T11:59:59Z"))
        .create()
        .await?;
    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T13:00:00Z"))
        .create()
        .await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.bars[22].checks, 1);
    assert_eq!(availability.bars[22].up, 0);
    assert_eq!(availability.bars[23].checks, 2);
    assert_eq!(availability.bars[23].up, 2);

    Ok(())
}

#[laravel::test]
async fn availability_clips_incidents_to_the_window(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;

    create!(Incident {
        monitor: &monitor,
        started_at: at("2026-12-08T06:00:00Z"),
        cause: "Code 500 reçu".into(),
    })
    .await?;
    create!(Incident {
        monitor: &monitor,
        started_at: at("2026-12-07T10:00:00Z"),
        resolved_at: Some(at("2026-12-07T11:00:00Z")),
        cause: "Code 503 reçu".into(),
    })
    .await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.incidents, 1);
    assert_eq!(availability.down_seconds, (23 * 3600) + (34 * 60) + 56);

    Ok(())
}

#[laravel::test]
async fn availability_ignores_negative_incident_durations(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;

    create!(Incident {
        monitor: &monitor,
        started_at: at("2026-12-09T11:00:00Z"),
        resolved_at: Some(at("2026-12-09T10:00:00Z")),
        cause: "Donnée incohérente".into(),
    })
    .await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.incidents, 1);
    assert_eq!(availability.down_seconds, 0);

    Ok(())
}

#[laravel::test]
async fn availability_is_empty_without_checks(_app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.bars.len(), 24);
    assert!(availability.bars.iter().all(|bar| bar.checks == 0 && bar.up == 0));
    assert_eq!(availability.incidents, 0);
    assert_eq!(availability.down_seconds, 0);

    Ok(())
}
```

- [ ] **Step 2: Lancer les tests pour vérifier qu'ils échouent**

Run: `cargo test availability`
Expected: FAIL à la compilation, `no method named availability` / types inconnus.

- [ ] **Step 3: Implémenter les types et la méthode**

Dans `src/models/monitor.rs`, au-dessus de `impl Monitor` (après les imports), ajouter :

```rust
pub struct Availability {
    pub bars: Vec<AvailabilityBar>,
    pub incidents: usize,
    pub down_seconds: i64,
}

pub struct AvailabilityBar {
    pub start: Timestamp,
    pub checks: i64,
    pub up: i64,
}

const AVAILABILITY_HOURS: i64 = 24;
```

Puis dans `impl Monitor`, à côté de `uptime`, ajouter `pub async fn availability(&self) -> laravel::Result<Availability>` qui :

1. calcule `now = laravel::now().timestamp()` et `window_start` = début de l'heure UTC courante moins `(AVAILABILITY_HOURS - 1) * 3600` secondes, via `Timestamp::from_second(now.as_second().div_euclid(3600) * 3600 - (AVAILABILITY_HOURS - 1) * 3600)?` ;
2. charge les checks du moniteur avec `Check::checked_at.ge(window_start)` (aucune borne haute) ;
3. construit 24 `AvailabilityBar` dont `start` vaut `window_start` + `n * 3600` secondes ;
4. range chaque check à l'index `((check.checked_at.as_second() - window_start.as_second()) / 3600).clamp(0, AVAILABILITY_HOURS - 1)`, incrémente `checks`, et `up` si `check.is_up` ;
5. charge tous les incidents du moniteur (filtre `Incident::monitor_id.eq(self.id)`) et, pour chacun, ignore-le si `started_at > now` ou si `resolved_at.unwrap_or(now) < window_start` ; sinon incrémente `incidents` et ajoute `(min(résolu ou now, now) - max(started_at, window_start)).max(0)` à `down_seconds` ;
6. renvoie le tout.

Rappel : `Timestamp` expose `as_second()` ; les comparaisons/`.max()`/`.min()` passent par `Ord`. Le module importe déjà `Timestamp`.

Dans `src/models/mod.rs`, exporter les nouveaux types :

```rust
pub use monitor::{Availability, AvailabilityBar, Monitor, MonitorFactory, MonitorPolicy, MonitorStatus};
```

- [ ] **Step 4: Lancer les tests pour vérifier qu'ils passent**

Run: `cargo test availability`
Expected: PASS (5 tests).

- [ ] **Step 5: Lint et commit**

```bash
cargo clippy --all-targets
cargo fmt
git add tests/monitor_availability.rs src/models/monitor.rs src/models/mod.rs
git commit -m "Add hourly availability buckets to monitors"
```

---

### Task 2: Exposer la prop sur la page d'un moniteur

**Files:**
- Modify: `tests/monitor_availability.rs`
- Modify: `src/http/handlers/monitors.rs:55-69` (page `show`) et après `uptime_of`

**Interfaces:**
- Consumes: `Monitor::availability()` de la tâche 1.
- Produces: prop Inertia `availability` = `{ bars: [{ start, checks, up }], incidents, down_seconds }`, lazy + live sur `updates_of(monitor_id)`.

- [ ] **Step 1: Écrire le test qui échoue**

Ajouter à `tests/monitor_availability.rs` (et compléter les imports avec `use app::http::handlers::monitors;` et `use app::models::User;`) :

```rust
#[laravel::test]
async fn the_monitor_page_receives_twenty_four_availability_bars(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;
    Check::factory().for_(Check::monitor, &monitor).create().await?;

    app.get(route!(monitors::show, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("monitors/Show")
        .has_count("availability.bars", 24)
        .equals("availability.bars.23.checks", 1);

    Ok(())
}
```

- [ ] **Step 2: Lancer le test pour vérifier qu'il échoue**

Run: `cargo test the_monitor_page_receives`
Expected: FAIL, la prop `availability` est absente.

- [ ] **Step 3: Implémenter la prop**

Dans `src/http/handlers/monitors.rs`, ajouter la prop à `inertia::render` de `show`, sur le même modèle que `uptime` :

```rust
availability => inertia::lazy(async move || availability_of(monitor_id).await).live(updates_of(monitor_id)?),
```

Puis, après `uptime_of`, ajouter :

```rust
async fn availability_of(monitor_id: u64) -> laravel::Result<Value> {
    let monitor = Monitor::find_or_fail(monitor_id).await?;
    let availability = monitor.availability().await?;

    Ok(json!({
        "bars": availability.bars.iter().map(|bar| json!({
            "start": bar.start,
            "checks": bar.checks,
            "up": bar.up,
        })).collect::<Vec<_>>(),
        "incidents": availability.incidents,
        "down_seconds": availability.down_seconds,
    }))
}
```

- [ ] **Step 4: Lancer les tests pour vérifier qu'ils passent**

Run: `cargo test availability`
Expected: PASS (6 tests).

- [ ] **Step 5: Commit**

```bash
cargo clippy --all-targets
git add tests/monitor_availability.rs src/http/handlers/monitors.rs
git commit -m "Expose 24 hour availability on the monitor page"
```

---

### Task 3: Afficher les barres dans la page React

**Files:**
- Modify: `resources/js/types/index.ts`
- Create: `resources/js/components/AvailabilityBars.tsx`
- Modify: `resources/js/pages/monitors/Show.tsx`

**Interfaces:**
- Consumes: la prop `availability` de la tâche 2, et `formatDuration` / `formatPercent` / `formatTime` de `resources/js/lib/format.ts`.
- Produces: composant `AvailabilityBars` prenant `{ availability: Availability }`.

Pas de lanceur de tests frontend dans le projet : la vérification est `npm run types:check` puis `npm run build`.

- [ ] **Step 1: Ajouter les types**

Dans `resources/js/types/index.ts`, après `Uptime` :

```ts
export interface AvailabilityBar {
    start: string;
    checks: number;
    up: number;
}

export interface Availability {
    bars: AvailabilityBar[];
    incidents: number;
    down_seconds: number;
}
```

- [ ] **Step 2: Créer le composant**

Créer `resources/js/components/AvailabilityBars.tsx` :

```tsx
import { formatDuration, formatTime } from '../lib/format';
import type { Availability, AvailabilityBar } from '../types';

const colors = (bar: AvailabilityBar) => {
    if (bar.checks === 0) return 'bg-zinc-200';
    const share = bar.up / bar.checks;
    if (share >= 0.99) return 'bg-emerald-500';
    if (share >= 0.95) return 'bg-lime-500';
    if (share >= 0.85) return 'bg-amber-400';
    if (share >= 0.5) return 'bg-orange-500';
    return 'bg-red-500';
};

const label = (bar: AvailabilityBar) => {
    const start = new Date(bar.start);
    const end = new Date(start.getTime() + 3_600_000);
    const range = `${formatTime(start.toISOString())} – ${formatTime(end.toISOString())}`;

    if (bar.checks === 0) return `${range} · aucune vérification`;
    return `${range} · ${bar.up}/${bar.checks} checks OK (${Math.round((bar.up / bar.checks) * 100)} %)`;
};

export default function AvailabilityBars({ availability }: { availability: Availability }) {
    const incident = availability.incidents > 1 ? 'incidents' : 'incident';

    return (
        <div>
            <div className="flex h-10 gap-1" role="img" aria-label="Disponibilité des dernières 24 heures">
                {availability.bars.map((bar) => (
                    <div key={bar.start} className={`min-w-0 flex-1 rounded-full ${colors(bar)}`} title={label(bar)} />
                ))}
            </div>
            <p className="mt-3 text-sm text-zinc-500">
                {availability.incidents} {incident}, {formatDuration(availability.down_seconds)} d'indisponibilité
            </p>
        </div>
    );
}
```

- [ ] **Step 3: Brancher la page**

Dans `resources/js/pages/monitors/Show.tsx` :

1. importer le composant (`import AvailabilityBars from '../../components/AvailabilityBars';`) et le type `Availability` ;
2. ajouter `availability: Availability;` à `Props` et à la déstructuration ;
3. remplacer la grille des trois cartes par le panneau puis une grille à deux colonnes :

```tsx
<section className="rounded-xl bg-white p-5 shadow-sm">
    <div className="mb-4 flex items-baseline justify-between gap-3">
        <h2 className="font-medium">Disponibilité (24 h)</h2>
        <span className="text-sm font-semibold tabular-nums">{formatPercent(uptime.day)}</span>
    </div>
    <AvailabilityBars availability={availability} />
</section>

<section className="grid grid-cols-1 gap-4 sm:grid-cols-2">
    {windows.map(({ key, label }) => (
        <div key={key} className="rounded-xl bg-white p-5 shadow-sm">
            <div className="text-sm text-zinc-500">{label}</div>
            <div className="mt-1 text-2xl font-semibold tabular-nums">{formatPercent(uptime[key])}</div>
        </div>
    ))}
</section>
```

4. réduire `windows` à `week` et `month` (libellés inchangés).

- [ ] **Step 4: Vérifier les types et le build**

Run: `npm run types:check`
Expected: PASS, aucune erreur.

Run: `npm run build`
Expected: PASS, assets générés.

- [ ] **Step 5: Commit**

```bash
git add resources/js/types/index.ts resources/js/components/AvailabilityBars.tsx resources/js/pages/monitors/Show.tsx
git commit -m "Show 24 hour availability bars on the monitor page"
```
