# CIPHER-1 Archive Manager — design specification
Status: proposed, not implemented. Related: #24, #25.
## Desktop layout
Windows 11-inspired, independent brand. Dark palette: #101923, #18232F, #243342, #38BDF8; light mode and system preference. Resizable window, menu (File, Edit, View, Tools, Settings, Help), toolbar (Add, Extract, Test, Open, Delete, Search, Info), address bar, folder tree, sortable file table (name, original size, packed size, type, modified date), status bar. Multi-select, drag/drop, keyboard navigation and screen-reader labels.
## Dialogs
- Create: destination .c1, store/fast/normal/high/maximum/auto profiles (enable only implemented profiles), worker count, verify after creation.
- Extract: selected/all entries, destination, skip/rename/ask on collision; default no overwrite, explicit output budget.
- Progress: measured bytes, speed, memory and ETA; cancellation with safe cleanup. Never display invented metrics.
- Settings: six languages (MN/EN/RU/ZH/JA/KO), system/light/dark, own Explorer verbs, opt-in .c1 association only, offline operation.
## Engine contract
One Rust engine exposes list/create/extract/verify/rewrite. Archive modification uses verified transactional replacement; preserve original on failure. Reject traversal, unsafe paths and reparse points. Bound resource usage; no external archive executables. Do not expose unsupported features as working. Encryption requires separate reviewed design.
## Acceptance
Windows 10/11 offline VM; Unicode, keyboard and screen-reader navigation, 100–200% DPI, high contrast, cancellation, malformed archive, collision, large file and folder round trips, coexistence with other archivers, uninstall cleanup. CI, dependency/license inventory, signed installer, independent review and representative benchmark before production. Target date 2027-09-30 is conditional.
