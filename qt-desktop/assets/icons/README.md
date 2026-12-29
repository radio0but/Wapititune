# WapitiTune icon system

Original AGPL-3.0-only SVGs. The app identity remains the established elk/disc logo.
All functional symbols use a 24×24 viewBox, a 1.8-unit rounded stroke, and a shared optical margin. Transport uses filled silhouettes for instant recognition. Use 17–18 logical pixels in navigation, 22 for primary transport; keep the control hit area larger than the icon. Tint with Qt's `AbstractButton.icon.color` or its standard theme palette. Provide translated accessible names and text/tooltip; don't communicate state by color alone. Use the neutral slate placeholder variants for missing cover art, never over real artwork. No emoji, external icon fonts, or desktop icon-theme dependency in the migrated controls.

Resources: `qrc:/wapititune/icons/<name>.svg`. Example:
```qml
ToolButton {
    icon.source: "qrc:/wapititune/icons/playlist.svg"
    icon.width: 18
    icon.height: 18
    text: qsTranslate("WapitituneUI", "Listes de lecture")
}
```

FR : formes simples à trait arrondi, grille commune, palette claire/sombre Qt, pictogrammes vectoriels indépendants du thème d'icônes Linux. Les icônes non encore raccordées sont disponibles pour les interfaces futures.
