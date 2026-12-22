# Feuille de route technique — FXMP OS

Cette liste suit les travaux non encore validés. Elle n'indique pas qu'une fonction est présente ni prête à publier.

## En cours : Dock natif

- [ ] Terminer la PR #79 (réglages Dock intégrés à FXMP OS) sans retirer le programme Dock actuel tant que la parité n'est pas démontrée.
- [x] Sur la branche #79 uniquement : verrouiller `tauri-plugin-dock` sur une révision Git immuable et examiner ses sources et son script C++ de compilation.
- [x] Sur #79 uniquement : bridge borné et harnais Win32 synthétique, CI du plugin réussie ; ce n'est pas encore une validation de main.
- [ ] Valider le véritable renderer et ses workers lors de l'arrêt, notamment en cas de timeout ; mesurer le coût idle.
- [ ] Vérifier le build Windows natif et les artefacts NSIS/MSI, ainsi que les capacités Tauri limitées à la fenêtre autorisée.
- [ ] Tester manuellement le Dock sous Windows : raccourcis Maintenir/Basculer, focus avec jeu au premier plan, moniteurs et DPI multiples, sélection de dossier, sauvegarde/restauration des réglages, fermeture et redémarrage.
- [ ] Ne supprimer les composants Win32 de secours qu'après validation fonctionnelle explicite.

## Validation et livraison

- [ ] Maintenir la CI frontend (TypeScript et Next.js), la CI Rust Windows stable/MSRV et les vérifications de sécurité.
- [ ] Vérifier le manifeste `latest.json`, les signatures Minisign et les SHA-256 des MSI/NSIS avant chaque publication.
- [ ] Garder les versions `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` et `src-tauri/Cargo.lock` synchronisées.
- [x] Au 22/12 : runner Windows x64 dédié de nouveau enregistré et en ligne (`fxmpos-ci`), approbation obligatoire de tous les forks externes.
- [ ] Limiter en permanence le runner CI Windows local aux branches approuvées, sans exécuter directement les PR externes ni les branches Dependabot. Confirmer les checks des nouveaux candidats ; un runner en ligne n'est pas une CI verte.

## Suivi distinct

- [ ] Suivre l'alerte GLib Linux dans l'issue #7 : la distribution officielle FXMP OS reste Windows x64 et la présence d'une dépendance Linux dans le verrou ne signifie pas que l'alerte soit corrigée.
- [ ] Vérifier en conditions réelles l'overlay, les réglages persistants, les notifications et les mesures système sans étendre les permissions ni transmettre de données locales.

Voir aussi `AGENTS.md`, `UPDATE.md` et `TAURI_PLUGIN_REVIEW.md` pour les contraintes détaillées du projet.

## Audit Desktop — décembre 2026

Voir [DESKTOP-PERFORMANCE-ROADMAP.md](DESKTOP-PERFORMANCE-ROADMAP.md) pour les tickets, références, états par SHA et priorités de démarrage, monitoring, overlay, Dock et CI. Le [protocole de validation](DESKTOP-PERFORMANCE-VALIDATION.md) fixe les scénarios et les preuves à consigner. Les budgets sont des propositions, non des mesures acquises.

- [ ] #107 : qualifier les sept PR Dependabot ouvertes (instantané du 22/12) à CI skipped sur environnement approuvé, par lots séparés ; réexaminer #102/#115 ensemble et ne pas fusionner de migrations majeures Windows sans validation native.
- [ ] #104 : readiness, démarrage interactif/background et récupération.
- [ ] #105 : collecteur compact/détaillé, cadence, single-flight et soak.
- [ ] #106 : isolation des surfaces, pause et validation multi-écrans.
- [ ] #7 : backport GLib déjà intégré via #95 ; build Linux complet et revue FFI encore requis.
