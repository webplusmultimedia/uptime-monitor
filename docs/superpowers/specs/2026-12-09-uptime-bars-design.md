# Barres de disponibilité 24 h — conception

Date : 2026-12-09 · Projet : `devopcode-rust`

## Intention

Sur la page d'un moniteur, remplacer la carte « Disponibilité 24 h » (un simple pourcentage) par une rangée de 24 barres horaires, dans l'esprit d'UptimeRobot / Better Stack : on voit d'un coup d'œil quand le site a flanché, pas seulement le chiffre global. Référence visuelle fournie par l'utilisateur : carte sombre « Last 24 hours · 100 % · 0 incidents, 0 m down » avec des pills vertes.

Le choix de l'utilisateur : une barre représente **la proportion de checks réussis dans l'heure**, pas un état binaire. Les couleurs sont graduées (vert, jaune, orange, rouge), pas seulement vert/rouge.

## Objectifs

1. 24 barres d'une heure couvrant les dernières 24 h, hauteur uniforme, forme arrondie.
2. Couleur de chaque barre selon le taux de réussite de l'heure (barème ci-dessous) ; gris si aucun check (moniteur en pause, ou avant sa création).
3. En-tête : libellé « Disponibilité (24 h) » et pourcentage global à droite (réutilise la valeur `day` existante, sans décimales inutiles).
4. Pied : nombre d'incidents chevauchant les 24 h et durée totale d'indisponibilité dans la fenêtre, tronquée aux bornes.
5. Infobulle par barre : plage horaire locale, checks réussis / total, pourcentage.
6. Mise à jour en direct avec le reste de la page (même listener `MonitorChecked`).
7. Calcul et agrégation côté serveur, testés en Rust.

## Non-objectifs

- Pas de vue 7 j / 30 j en barres (les cartes de pourcentage restent).
- Pas de nouvelle table ni migration : les `checks` (30 jours) et `incidents` suffisent.
- Pas de librairie de graphe pour ces barres : du HTML/Tailwind, Recharts reste pour les temps de réponse.

## Contraintes

- Intervalle de check 1, 5 ou 15 min → 60, 12 ou 4 checks par heure. Le barème doit rester lisible dans les trois cas.
- Une heure sans check n'est ni verte ni rouge : gris.
- Le framework n'a pas de fuseau applicatif : l'horloge et le stockage sont en UTC (voir `time.md` de `laravel-rust`). Les tranches sont donc alignées sur des heures UTC, et le navigateur formate les bornes en heure locale (`Intl`, déjà utilisé). Pour un décalage entier (France, UTC+1/+2), une tranche UTC coïncide exactement avec une heure locale ; seul un fuseau à décalage d'une demi-heure verrait des barres décalées. Aligner sur le fuseau du navigateur demanderait de le transmettre au serveur ; écarté pour cette vue.
- Aucune heure UTC n'apparaît dans l'interface.

## Approches envisagées

- **A. Tout côté React** : découper la prop `checks` existante en tranches. Le plus petit diff, mais logique non testée en TypeScript et résumé d'incidents approximatif (la prop `incidents` est limitée aux 20 derniers, toutes périodes confondues).
- **B. Côté serveur (retenue)** : helper Rust à côté de `Monitor::uptime`, prop dédiée, composant d'affichage simple. Logique testable avec `cargo test`, résumé exact, cohérent avec `uptime_of` et le live. Un peu plus de code.

L'utilisateur a choisi B.

## Décisions

- **Barème de couleurs** (part de checks réussis dans l'heure) :
  - aucun check → `zinc-200` (gris) ;
  - ≥ 99 % → vert (`emerald-500`) ;
  - ≥ 95 % → vert-jaune (`lime-500`) ;
  - ≥ 85 % → jaune (`amber-400`) ;
  - ≥ 50 % → orange (`orange-500`) ;
  - < 50 % → rouge (`red-500`).
  Exemples : 4/4 vert, 3/4 jaune, 2/4 orange, 1/4 rouge ; 11/12 vert-jaune.
- **Découpage** : 24 tranches d'une heure, alignées sur l'heure, la dernière étant l'heure en cours (partielle). Chaque check appartient à la tranche contenant `checked_at`.
- **Source des données** : une requête des checks de la fenêtre, puis agrégation en Rust (comme `uptime`), pas de `GROUP BY` SQL.
- **Incidents et minutes down** : incidents dont `started_at <= maintenant` et (`resolved_at` nul ou `resolved_at >= début de fenêtre`), durée tronquée à `[début de fenêtre, maintenant]`.
- **Emplacement** : la carte « 24 h » des trois pourcentages est remplacée par ce panneau, au-dessus du graphe des temps de réponse ; les cartes 7 j et 30 j passent sur une ligne à deux colonnes.
- **Contrat de prop** : `availability = { bars: [{ start, checks, up }], incidents, down_seconds }`, en lazy + live comme les autres props de `show`.
- **Tests** : test direct du helper (checks répartis sur des heures, heure vide, incident tronqué aux bornes) ; pas de test de framework ni de rendu React.

## Laissé au constructeur

- Classes Tailwind exactes (largeur des pills, espacement, responsive : les 24 barres doivent tenir sur mobile sans défilement horizontal).
- Contenu et style de l'infobulle.
- Libellés du pied de carte (accord singulier/pluriel, format de durée — réutiliser `formatDuration`).
- Détail du formatage du pourcentage d'en-tête (supprimer les `,00`).
