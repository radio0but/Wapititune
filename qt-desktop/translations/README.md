# Wapititune interface translations

French is the source language. Qt Linguist catalogs are embedded in the
application at build time. The system language is the default; a supported
language can be chosen in **Preferences → General → Interface language** and
takes effect at the next launch. Unsupported system languages fall back to
English. The default language choice is separate from library contents.

## Updating or adding a translation

Install the Qt 6 Linguist tools (including `lupdate` and `lrelease`) for the
same Qt version used to compile the desktop application. The build locates
`lrelease` through `QMAKE -query QT_HOST_BINS`; set `LRELEASE` explicitly
if needed.

Run from the project root:

```sh
python qt-desktop/translations/update.py
python qt-desktop/translations/update.py --add es
```

Open the versioned `wapititune_es.ts` in Qt Linguist, translate the messages,
and rebuild. No code change is needed to register the added locale. System
locale matching considers the exact locale and base language; the preference
selector lists the embedded catalogs in their native languages. French itself
is already represented by the untranslated source strings.

Use `qsTranslate("WapitituneUI", "...")` for fixed presentation text.
`WapitituneStatus` is generated from constant Rust backend status messages.
Never translate library names, song/artist/album metadata, persistent IDs,
protocol codes, paths, sort keys or data passed to a backend action. Translate
display copies separately when a raw value is also used for control flow.
New formatted messages should use complete translatable templates with
placeholders rather than joining translated fragments, and plural-aware
translations where appropriate.

The English catalog covers extracted static and conditional interface text,
constant backend statuses, structured scan/copy/import/preview counters,
native media compatibility explanations, and major AI/remote messages.
Formatted worker messages carry their untranslated diagnostics and explicit
template arguments separately; arbitrary file paths, song metadata and
diagnostic details are never used as translation keys. The single-pass
placeholder renderer prevents literal text such as `%2` in a filename from
being substituted a second time.

Remaining limitations: arbitrary lower-level error strings from core Rust,
OS/Qt diagnostics and JSON reports are shown verbatim. Some generated
smart-playlist, native undo and recommendation result messages, and
user-entered/default names, remain in their original language. The English
catalog is not a claim of complete human-reviewed localization. For further
coverage, convert remaining generated messages to structured presentation
templates and review all feature dialogs in context.

```sh
python scripts/test-i18n-catalog.py
```

The synthetic regression uses the actual Qt entry point, runs isolated
without host media, sound, USB or network, and checks FR/EN, override/restart,
and unchanged playlist names/order and catalog bytes:

```sh
python scripts/test-i18n-gui.py --cli target/debug/rockdock --qt qt-desktop/target/debug/rockdock-qt
```
