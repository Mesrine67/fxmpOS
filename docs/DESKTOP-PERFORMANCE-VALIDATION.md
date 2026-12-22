# Protocole de validation Desktop — FXMP OS

Complément de la [roadmap](DESKTOP-PERFORMANCE-ROADMAP.md). Ce document définit des tests à réaliser, pas des résultats. Les valeurs proposées sont des budgets de qualification initiaux à confirmer à partir du baseline, non des performances déjà observées. Les tickets #104, #105, #106, #107 et #79 restent propriétaires des changements de code.

## 1. Préparation reproductible

- Baseline A : main au SHA exact retenu ; candidat B : branche/commit exact, puis candidat combiné si plusieurs PR.
- Consigner version applicative, Windows et WebView2, CPU/GPU/RAM, mode d'alimentation, résolutions/DPI (sans identifiant matériel unique), versions Node/pnpm/Rust/MSRV et profil de build. Utiliser les mêmes paramètres et mêmes outils pour A et B.
- Utiliser une VM Windows jetable ou un compte de test dédié sans secrets, avec dossier de contenu synthétique. Ne pas écraser le profil réel, ni remplacer l'installation de développement, ni réutiliser un binaire d'une autre révision.
- Pour chaque candidat, vérifier les SHA-256 des binaires et installateurs localement. Noter les changements indépendants (mise à jour OS, antivirus, GPU, cache, workload).
- Mesurer démarrage à froid (nouvelle session/VM restaurée, méthode identique) et à chaud séparément ; ne pas appeler « froid » un simple redémarrage de l'app. Alterner A/B puis B/A. Minimum proposé : 20 lancements par version et scénario ; noter le nombre de mesures valides et les échecs. Ne pas éliminer silencieusement les timeouts.
- Au repos, stabiliser 60 s puis échantillonner à 1 s pendant 10 min ; répéter au moins trois fois par scénario A/B. Soak proposé : 60 min de cycles de navigation/masquage synthétiques et 10 min de repos final, sans test de saisie réelle.

## 2. Scénarios et critères de passage

| ID | Ticket | Cas | Attendu observable |
|---|---|---|---|
| ST-01 | #104 | Démarrage interactif froid/chaud | Main visible et utilisable après readiness ; pas de flash noir ni double fenêtre persistante |
| ST-02 | #104 | Lancement --background | Aucun flash/splash/main visible ; tray et fonctionnalités autorisées disponibles |
| ST-03 | #104 | Readiness tardive, absente, répétée | Récupération visible sur lancement interactif ; pas de boucle, signal dupliqué sans effet |
| ST-04 | #104 | Instance unique, navigation tray avant readiness | Destination valide délivrée une fois ; aucune navigation perdue ; pas de réaffichage involontaire |
| ST-05 | #104 | Fermer vers tray, Quitter explicite, reprise veille | Masquage normal, sortie complète et reprise cohérente |
| MO-01 | #105 | Dashboard compact et monitoring détaillé simultanés | Pas de double refresh inutile ; single-flight ; timestamp de mesure, inconnues conservées |
| MO-02 | #105 | Fenêtre masquée, route quittée, monitoring en pause | Aucun nouveau polling détaillé après arrêt ; requête en vol ignorée si devenue obsolète |
| MO-03 | #105 | Échec, compteur réseau reset, reprise veille | Aucun débit inventé ; premier delta inconnu ; reprise immédiate avec nouveau timestamp |
| MO-04 | #105 | 60 min de soak | Historique CPU/RAM borné à 7 jours, liste max 50 processus ; pas de croissance continue inexpliquée |
| OV-01 | #106 | Deux écrans, DPI mixtes, coordonnées négatives | Placement borné à la zone de travail, écran préféré ou fallback principal |
| OV-02 | #106 | Débrancher écran, déplacement, redémarrage | Repositionnement récupérable et persistance ; rollback si sauvegarde échoue |
| OV-03 | #106 | Main/overlay/Input Viewer visibles puis masqués | Pas d'updater, navigation ou collecteurs non autorisés dans les surfaces secondaires ; thème partagé |
| OV-04 | #106 | Input Viewer activé explicitement puis masqué | Arrêt des activités de collecte ; aucune persistance, journal, transmission ni extension des données d'entrée. Simulation synthétique uniquement |
| DK-01 | #79 | Appui/relâchement rapides, répétitions, changement de mode/raccourci | Aucun maintien bloqué ; une bascule par appui ; ordre conservé |
| DK-02 | #79 | Choix dossier synthétique, réglages, focus et DPI | Parité documentée ; restitution après redémarrage ; pas de changement de focus non sollicité |
| DK-03 | #79 | Démarrage/arrêt lent, fermeture terminale, renderer réel | Timeout remonté si nécessaire ; aucun redémarrage après sortie terminale, aucun worker possédé restant après arrêt réussi |
| DK-04 | #79 | Ancien helper déjà présent, démarrage du plugin | Pas de contrôle d'une instance étrangère ni de bascule automatique ; garder le fallback empaqueté |
| CI-01 | #107 | Diff/lockfile dépendances | Validation du SHA exact et du candidat combiné ; skipped/cancelled ne valent pas pass |
| CI-02 | #107 | Install/upgrade/désinstall NSIS et MSI, Restart Manager | Dans VM dédiée, arrêt propre des seules instances concernées ; préservation des préférences en upgrade |
| CI-03 | #107 | Artefacts, manifeste et signature updater | Version cohérente, NSIS/MSI seuls, empreintes et signature valides ; rejet signature incorrecte |
| CI-04 | #107 | Contrat de permissions et sécurité | Aucun droit supplémentaire sans justification ; capacités séparées ; contrôle CodeQL et alertes applicables |

### Mesures et budgets proposés

| Mesure | Méthode | Critère provisoire |
|---|---|---|
| Démarrage | Monotonic Rust : entrée run/setup, monitor prêt, création WebView, page chargée, readiness main et fenêtre utilisable | Aucun timeout/flash ; p50 et p95 du candidat non dégradés au-delà de 10 % par rapport au baseline |
| CPU idle | Temps CPU cumulé du processus hôte et des descendants attribuables, delta / durée ; indiquer si normalisé par cœurs logiques | Pas de hausse persistante de plus de 1 point CPU machine, à confirmer après estimation du bruit |
| RAM idle | Somme Private Bytes pour les processus attribuables ; Working Set séparé (pages partagées potentiellement comptées plusieurs fois) | Pas de hausse de plus de 10 % sur médiane stable sans justification |
| Soak | Private Bytes, handles et nombre de processus au début/fin et tendance pendant le run | Pas de croissance monotone répétée inexpliquée ; aucun processus détenu orphelin après sortie |
| Activité des surfaces | Compteurs agrégés d'appels IPC par classe, timers et refresh natifs | Zéro nouveau polling détaillé après pause/masquage ; aucune permission ajoutée pour mesurer |

Rapporter p50/p95 sur les démarrages, et p99 uniquement avec un échantillon suffisamment grand (proposition : au moins 100 mesures par variante ; sinon N/A). Rapporter les valeurs absolues et écarts, avec taux d'échec. Ne pas additionner CPU normalisé et CPU non normalisé. Un budget dépassé entraîne analyse et validation explicite, pas une modification silencieuse du seuil après mesure.

Attribution : isoler le processus principal et les descendants WebView2 réellement liés à la session de test ; noter séparément le helper Dock externe pour A et le coût incrémental du moteur in-process pour B (Dock fermé/ouvert). Ne jamais agréger toutes les instances WebView2 de la machine. Les métriques de processus agrégées ne doivent pas contenir de chemins de profils, lignes de commande, utilisateurs, entrées clavier/souris, secrets ni identifiants uniques. Pas de port debug de production ; aucune télémétrie externe.

## 3. Contrôles de build et sécurité

Depuis le checkout exact et après examen du code, sur environnement approuvé et isolé :

```powershell
pnpm install --frozen-lockfile
pnpm lint
pnpm typecheck
pnpm build:windows-native
pnpm build
node --test scripts/github-release.test.mjs scripts/updater-release-url.test.mjs
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --locked --manifest-path src-tauri/Cargo.toml
cargo +1.95.0 check --locked --manifest-path src-tauri/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets
node scripts/validate-release-source.mjs
```

Prérequis : Windows x64, MSVC/SDK, WebView2, Node/pnpm épinglés par le dépôt, Rust stable et MSRV. Adapter le plan d'exécution aux cibles et tests réellement disponibles. Les commandes lint/test/clippy proposées ne sont pas déclarées déjà intégrées ni vertes. Ne pas remplacer un résultat bloqué par un résultat skipped. Exécuter les scripts de release en mode local sans variables de release CI ; le dernier contrôle ne publie rien.

Pour Dependabot, examiner séparément les changements, scripts de dépendances et lockfiles avant exécution sur VM jetable. Ne pas utiliser le runner personnel pour du code non approuvé. Les migrations majeures Windows et Windows-sys restent séparées tant que la compatibilité des appels natifs n'est pas démontrée. #7 et sa preuve Linux sont un lot distinct, sans réactivation des artefacts Linux.

## 4. Fiche de résultat à joindre au ticket propriétaire

```text
Scénario / date UTC :
Ticket / PR :
Baseline SHA et empreinte binaire :
Candidat SHA et empreinte binaire :
Environnement (versions, DPI, alimentation, sans identifiant unique) :
Protocole / nombre de répétitions :
Mesures A et B (unité, p50/p95, p99 si justifié) :
Échecs et écarts au protocole :
Résultat : PASS / FAIL / BLOCKED / NOT RUN
Logs agrégés et expurgés / lien CI exact :
Travaux restants et décision de revue :
```

Chaque ticket conserve sa preuve ; la roadmap référence le lien plutôt que dupliquer les logs. Un test synthétique de bridge n'est pas un test de renderer ; Cargo metadata n'est pas une compilation ; une CI sur ancien SHA n'est pas la validation du candidat actuel. Un échec de sécurité, un timeout non résolu ou un parcours installateur bloqué empêche la qualification. Aucun tag ni publication depuis cette PR documentaire.
