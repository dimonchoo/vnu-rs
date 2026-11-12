# Vendored data

- `language-subtag-registry.txt`: the IANA language subtag registry as upstream
  `validator/validator` ships it (`resources/language-subtag-registry.txt`, commit
  26b30abaf6fa9435e6f43bd38911add246b8c4e1, File-Date 2025-03-10). `build.rs` cuts it
  down to the fields `LanguageData` reads; `w:language` uses it.
