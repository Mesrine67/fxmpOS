# Roadmap technique Desktop FXMP OS

Audit initial : 12 décembre 2026. Mise à jour : 22 décembre 2026 (inventaire avant intégration des PR).
Base vérifiée : [4146683](https://github.com/Mesrine67/fxmpOS/tree/4146683aa6f0a5d93f9ed8b5676ec60719e6862a) (0.0.52, Tauri 2, Next.js static export, React, Rust et Dock externe). Cette PR #109 reste documentaire : aucun changement de runtime, de permissions, de dépendances ou de release.

## État et responsabilités

| Priorité | Ticket propriétaire | État au 22/12 | Prochain livrable |
|---|---|---|---|
| P0 | [#104](https://github.com/Mesrine67/fxmpOS/issues/104) — Startup | À réaliser | État Rust de readiness, lancement interactif/background et récupération, mesures A/B |
| P0 | [#107](https://github.com/Mesrine67/fxmpOS/issues/107) — CI/distribution | À réaliser | Preuves par SHA, tests ciblés, validation installateurs et cohérence version |
| P1 | [#105](https://github.com/Mesrine67/fxmpOS/issues/105) — Monitoring | À réaliser | Échantillons compact/détaillé, single-flight, cadence et mesure idle |
| P1 | [#106](https://github.com/Mesrine67/fxmpOS/issues/106) — Surfaces | À réaliser / vérifier | Isolation des providers, pause, matrice DPI/moniteurs |
| P1 | [#79](https://github.com/Mesrine67/fxmpOS/pull/79) — Dock | En cours, brouillon | Validation du renderer, des raccourcis, coût idle et NSIS/MSI |
| Distinct | [#7](https://github.com/Mesrine67/fxmpOS/issues/7) — GLib Linux | Backport intégré, validation restante | Build Linux complet et revue FFI ; pas de changement du périmètre Windows |

Un ticket ouvert n'est pas une fonctionnalité livrée. Une CI verte ne démontre ni les performances ni les parcours natifs réels. Voir [protocole de validation](DESKTOP-PERFORMANCE-VALIDATION.md) pour les scénarios, les critères et les preuves attendues.

## Constats vérifiés dans main

- **Startup (#104)** : [lib.rs](../src-tauri/src/lib.rs) construit main dans setup, initialise ResourceMonitor avant le WebView, puis affiche main sur PageLoadEvent::Finished. Les trois fenêtres configurées dans [tauri.conf.json](../src-tauri/tauri.conf.json) ont create:false ; main est néanmoins créé immédiatement. Le chargement de page ne prouve pas l'hydratation. Le signal de readiness doit appartenir à main, être idempotent et ne jamais réafficher une fenêtre volontairement masquée. Les commandes tray et instance unique doivent rester disponibles ; la création différée n'est qu'une option à mesurer.
- **Monitoring (#105)** : [system.rs](../src-tauri/src/commands/system.rs) possède déjà un ResourceMonitor partagé (System et NetworkRateSampler). Les échantillons détaillés rafraîchissent CPU, mémoire, processus et GPU ; le snapshot overlay utilise une collecte mémoire distincte. Séparer la demande compacte de la demande détaillée sans multiplier les collecteurs. Ne pas modifier le contrat des 50 processus, de l'historique CPU/RAM borné à 7 jours ou des valeurs inconnues.
- **Surfaces (#106)** : [layout.tsx](../app/layout.tsx) monte ThemeProvider et AppRuntimeShell pour toutes les routes ; [app-runtime-shell.tsx](../components/app-runtime-shell.tsx) compose updater, navigation, raccourcis et bootstrap overlay. L'[updater](../components/updater-provider.tsx), le [bootstrap overlay](../components/overlay-bootstrap.tsx) et les [raccourcis](../components/keyboard-shortcuts-runtime.tsx) possèdent déjà des gardes main ; ne pas présenter leurs effets natifs comme actifs sur les autres fenêtres sans mesure. Évaluer le coût des providers et subscriptions eux-mêmes, conserver le thème partagé. [overlay.rs](../src-tauri/src/commands/overlay.rs) traite déjà placement physique, clamp et fallback ; ne pas réimplémenter le drag.
- **Dock (#79)** : [dock.rs](../src-tauri/src/dock.rs) dans main lance encore le helper par spawn et utilise status synchrone pour fermer. La migration est exclusivement portée par #79. Le prototype in-process n'est pas le comportement publié de main.
- **CI (#107)** : [ci.yml](../.github/workflows/ci.yml) réserve les jobs natifs aux PR de Mesrine67 issues du même dépôt et aux push main, sur runner fxmpos-ci. Les checks ignorés ne valent pas une réussite ; ne pas ouvrir ce runner à des PR externes ni exécuter leur code avec pull_request_target. Au 22/12, le runner Windows x64 dédié `FXMP-OS-Windows-CI` est de nouveau enregistré et en ligne avec le label `fxmpos-ci`, et les workflows de tous les forks externes requièrent une autorisation (politique `all_external_contributors`). Ne pas approuver une exécution de code externe sur ce PC. Aucun job de ce lot n'est encore validé par le seul réenregistrement. Le User-Agent main contient encore 0.0.10-dev et le README annonce 0.0.44, alors que le manifeste Cargo/Tauri et la [dernière release publique v0.0.52](https://github.com/Mesrine67/fxmpOS/releases/tag/v0.0.52) correspondent à 0.0.52. Traiter ces écarts dans #107 et non dans la présente PR.

## État des PR et preuves disponibles (instantané du 22/12)

| PR | SHA examiné | Statut observé | Suite |
|---|---|---|---|
| [#79](https://github.com/Mesrine67/fxmpOS/pull/79) | [19c9f45](https://github.com/Mesrine67/fxmpOS/commit/19c9f45be53c47ea1ce356fb6207b27679512841) | Brouillon, en retard sur main ; [CI annulée](https://github.com/Mesrine67/fxmpOS/actions/runs/49212698384) | Valider hôte et parcours natifs |
| [#95](https://github.com/Mesrine67/fxmpOS/pull/95) | 89bad28 | Fusionnée ; [CI réussie](https://github.com/Mesrine67/fxmpOS/actions/runs/44866276638) | Garder #7 ouvert jusqu'à validation complète Linux |
| [#101](https://github.com/Mesrine67/fxmpOS/pull/101) | 02b572e | Fermée sans fusion ; [CI skipped](https://github.com/Mesrine67/fxmpOS/actions/runs/49141261723) | #115 est le nouveau lot npm à examiner |
| [#102](https://github.com/Mesrine67/fxmpOS/pull/102) | 46e114c | Ouverte, en retard sur main ; [CI skipped](https://github.com/Mesrine67/fxmpOS/actions/runs/48700239680) | Cross-spawn ; vérifier recouvrement du lockfile npm |
| [#103](https://github.com/Mesrine67/fxmpOS/pull/103) | 72e6f1b | Sans conflit ; [CI skipped](https://github.com/Mesrine67/fxmpOS/actions/runs/48887869422) | Cookie ; contrôler recouvrement Cargo |
| [#111](https://github.com/Mesrine67/fxmpOS/pull/111) | f4e5748 | Sans conflit ; [CI skipped](https://github.com/Mesrine67/fxmpOS/actions/runs/49141063914) | Lot Cargo mineur/patch |
| [#112](https://github.com/Mesrine67/fxmpOS/pull/112) | 2fb1b92 | Sans conflit ; [CI skipped](https://github.com/Mesrine67/fxmpOS/actions/runs/49141074159) | Windows API ; qualifier migration séparément |
| [#113](https://github.com/Mesrine67/fxmpOS/pull/113) | 1df4abd | Sans conflit ; [CI skipped](https://github.com/Mesrine67/fxmpOS/actions/runs/49141079710) | Windows-sys ; qualifier migration séparément |
| [#114](https://github.com/Mesrine67/fxmpOS/pull/114) | b08b533 | Ouverte, sans conflit ; [CI skipped](https://github.com/Mesrine67/fxmpOS/actions/runs/50657252354) | Action Tauri 1.0.1 ; vérifier la révision épinglée et le contrat de release sans publier |
| [#115](https://github.com/Mesrine67/fxmpOS/pull/115) | 0c2945d | Ouverte, sans conflit ; [CI skipped](https://github.com/Mesrine67/fxmpOS/actions/runs/50657457380) | Lot npm mineur/patch ; vérifier le recouvrement avec #102 |

La [CI initiale de #109](https://github.com/Mesrine67/fxmpOS/actions/runs/49015340713), la [CI du head ab30957](https://github.com/Mesrine67/fxmpOS/actions/runs/49215512331) et la [CI push de la base](https://github.com/Mesrine67/fxmpOS/actions/runs/48887554940) ont été annulées. Sept PR Dependabot restent ouvertes au moment de ce relevé ; leurs checks ignorés ne démontrent pas la compatibilité. Recontrôler le SHA exact de chaque PR après toute modification ou synchronisation.

### Preuve Dock disponible

La #79 épingle [tauri-plugin-dock 15147c4](https://github.com/Mesrine67/tauri-plugin-dock/commit/15147c46114ac0c54571e1dd8fa873a2fe59892a). La [CI du plugin](https://github.com/Mesrine67/tauri-plugin-dock/actions/runs/49212659012) a terminé avec succès (Rust Windows, liaison native, harnais synthétique, TypeScript). Les tests isolés du bridge ont été réussis sur PC-MIKE sous PowerShell 5/7 ; les trois tests Rust isolés du worker/tracker, rustfmt et Cargo metadata locked ont également réussi. Ce ne sont ni un test du vrai renderer ni une mesure du coût idle.

Le bridge limite l'acquisition du verrou à 250 ms, le polling startup et l'attente de fermeture à 2 s chacun. Un timeout n'est pas une preuve d'arrêt : watchers et workers d'icônes restent à tester. Conserver le binaire de secours sans bascule automatique, les permissions minimales et le draft jusqu'à qualification du moteur.

### Preuve GLib disponible

Le patch local est effectivement présent dans [Cargo.toml](../src-tauri/Cargo.toml) et Cargo.lock résout GLib 0.18.5 sans source registry. [patches/README.md](../patches/README.md) documente la provenance, les corrections supplémentaires et 226 tests du crate réussis sous Ubuntu WSL, sans exclusion. Cela ne démontre ni la correction upstream de la version 0.18.5 ni le build de l'application Linux complète. Ne pas fermer #7 sur cette seule preuve.

## Ordre de réalisation

1. **P0 #107, socle de validation** : figer le baseline exact, documenter les preuves et remettre des contrôles exploitables sur les candidats approuvés. Traiter les dépendances par lots distincts avec revue des lockfiles et validation finale sur la combinaison exacte ; ne pas mélanger migration majeure Windows avec le chantier startup.
2. **P0 #104, startup** : instrumenter d'abord la chaîne existante, tester la readiness et le background ; seulement ensuite décider si le splash ou une création différée est utile. Pas de délai artificiel ni de WebView permanent ajouté.
3. **P1 #105 et #106** : après le contrat de readiness, construire séparément le collecteur compact et les limites des surfaces. #105 possède les cadences/collecteurs, #106 possède le montage et cycle de vie des surfaces ; partager les tests d'intégration sans duplication.
4. **P1 #79, Dock** : poursuivre en parallèle la qualification isolée du plugin ; intégrer uniquement quand ses critères propres, les vérifications #107 et les interactions background/tray sont satisfaits. Ne pas copier ses changements dans #109.
5. Qualification combinée, sur un candidat Windows isolé : startup, idle, soak, overlay/Dock, reprise veille et upgrade NSIS/MSI. Aucun tag ni release depuis #109.

## Références (étude, non dépendances)
- [OpenCode Tauri historique](https://github.com/anomalyco/opencode/tree/799b2623cbb1c0f19e045d87c2c8593e83678bc0/packages/desktop/src-tauri) : fenêtres explicites et supervision.
- [OpenChamber Tauri historique](https://github.com/openchamber/openchamber/tree/996ffb08ee71689ab4b2b53b5d24412dd55d6e3a/packages/desktop/src-tauri) : splash mono-fenêtre, récupération.
- [OpenChamber profiling](https://github.com/openchamber/openchamber/tree/1232eeb7bb6fdd94586e4e48bf7f669e33e10e0e/scripts/perf) : instrumentation comparative.
- [Resource Monitor](https://github.com/openchamber/openchamber-resource-monitor/tree/ea43f7f650aae2cc97eafd978fc8981cfded42a8/src/service) : collecte à la demande et arbre de processus.
- [HébergTonServ Desktop — splash](https://github.com/Mesrine67/hebergtonserv-desktop/issues/210) : retour d'expérience sur WebView2.
- [FXMP Tools](https://github.com/Mesrine67/fxmp-tools/issues/142) : splash indépendant et readiness.
- [Tauri v2](https://v2.tauri.app/), [tauri-plugin-dock](https://github.com/Mesrine67/tauri-plugin-dock) : qualification séparée.

## Toolchain — décision du mainteneur

Conserver exclusivement pnpm et Node.js pour la toolchain JavaScript de ce dépôt. Aucun ajout de Bun, bun.lock, script, dépendance, sidecar ni workflow Bun, même expérimental. Les références externes sont des sources de pratiques desktop, IPC, supervision et mesures, sans reprise de leur gestionnaire de paquets. La migration Bun concerne uniquement hebergtonserv-desktop. Conserver Next export statique, AGENTS.md et lire les docs Next locales avant toute modification Next ; ne pas introduire Electron ou un serveur JS permanent.

Aucun gain de performance mesuré dans cette PR.
