# Audit Desktop FXMP OS — 12 décembre 2026

Base : 4146683aa6f0a5d93f9ed8b5676ec60719e6862a. Tauri 2, Next.js static export, React, Rust et Dock natif. Aucun changement de runtime dans cette PR.

| Priorité | Ticket | Travail |
|---|---|---|
| P0 | [#104](https://github.com/Mesrine67/fxmpOS/issues/104) | Startup conditionnel, readiness, récupération, tray/background |
| P0 | [#107](https://github.com/Mesrine67/fxmpOS/issues/107) | CI, tests, dépendances, packaging et cohérence des versions |
| P1 | [#105](https://github.com/Mesrine67/fxmpOS/issues/105) | Collecteur partagé et profiling |
| P1 | [#106](https://github.com/Mesrine67/fxmpOS/issues/106) | Overlay multi-écrans, isolation des surfaces |
| P1 | [#79](https://github.com/Mesrine67/fxmpOS/pull/79) | Dock plugin, lifecycle borné et parité |
| Distinct | [#7](https://github.com/Mesrine67/fxmpOS/issues/7) | GLib Linux, preuve du backport |

## Références (étude, non dépendances)
- [OpenCode Tauri historique](https://github.com/anomalyco/opencode/tree/799b2623cbb1c0f19e045d87c2c8593e83678bc0/packages/desktop/src-tauri) : fenêtres explicites et supervision.
- [OpenChamber Tauri historique](https://github.com/openchamber/openchamber/tree/996ffb08ee71689ab4b2b53b5d24412dd55d6e3a/packages/desktop/src-tauri) : splash mono-fenêtre, récupération.
- [OpenChamber profiling](https://github.com/openchamber/openchamber/tree/1232eeb7bb6fdd94586e4e48bf7f669e33e10e0e/scripts/perf) : instrumentation comparative.
- [Resource Monitor](https://github.com/openchamber/openchamber-resource-monitor/tree/ea43f7f650aae2cc97eafd978fc8981cfded42a8/src/service) : collecte à la demande et arbre de processus.
- [HébergTonServ Desktop — splash](https://github.com/Mesrine67/hebergtonserv-desktop/issues/210) : retour d'expérience sur WebView2.
- [FXMP Tools](https://github.com/Mesrine67/fxmp-tools/issues/142) : splash indépendant et readiness.
- [Tauri v2](https://v2.tauri.app/), [tauri-plugin-dock](https://github.com/Mesrine67/tauri-plugin-dock) : qualification séparée.

## Constats et ordre
Main est déjà create:false mais construit dans setup. PageLoadEvent::Finished ne prouve pas l'hydratation. Aucun splash en --background ; ne pas ajouter un WebView permanent. Garder les préférences, ACL et signatures. Mesurer les coûts avant de déplacer le monitor ou les providers.
Le collecteur natif existe ; éviter les snapshots complets pour le dashboard compact. Pause en arrière-plan, historique borné et aucune extension des données personnelles. Le Dock actuel utilise spawn et status synchrone ; la PR #79 reste propriétaire de sa migration, sans supprimer le fallback avant parité.
Les PR #101 et #102 ne sont pas fusionnables actuellement, #103 est fusionnable mais les trois CI sont skipped. La PR #79 est en brouillon et non fusionnable. Ne pas contourner les règles runner. Valider sur environnement isolé sans secrets, puis smoke Windows autorisé. Aucun gain mesuré. Préserver les instructions AGENTS.md, lire docs Next locales avant code, ne pas introduire Electron ou serveur JS permanent. Références historiques à adapter, pas à copier aveuglément.

## Toolchain — décision du mainteneur

Conserver exclusivement pnpm et Node.js pour la toolchain JavaScript de ce dépôt. Aucun ajout de Bun, bun.lock, script, dépendance, sidecar ni workflow Bun, même expérimental. Les références externes sont limitées aux pratiques desktop, IPC, supervision et mesures, sans reprise de leur gestionnaire de paquets. La migration Bun concerne uniquement hebergtonserv-desktop.
