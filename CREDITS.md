# Credits

## Lucent

Jevallene started from the source of [Lucent](https://github.com/Ayoub-Yone/Lucent) by Ayoub-Yone (MIT License),
renamed, cleaned of the original branding and update channel, and given a new logo. The original copyright notice
is kept in `LICENSE` as the MIT License requires.

## Orchard Core (concepts only)

Jevallene's module vocabulary borrows ideas from [Orchard Core](https://github.com/OrchardCMS/OrchardCore),
the open-source .NET CMS by the .NET Foundation and contributors, licensed under the BSD 3-Clause License
([LICENSE.txt](https://github.com/OrchardCMS/OrchardCore/blob/main/LICENSE.txt)).

Ideas taken, re-implemented from scratch in TypeScript and Rust:

- **Modules you can switch on and off** (Orchard "features"): Settings › Modules hides a widget module from the
  dock and the picker without losing its place in the layout (`disabledModules`).
- **Recipes**: a JSON file that sets up a site in one step in Orchard; here a `.jevallene-recipe.json` holds a dock
  layout and its look (`src/lib/recipes.ts`), with three starter recipes and import / export.
- **Declared capabilities per module** (Orchard module manifests): each widget lists what it reads or changes on
  the PC (`capabilities` in `src/widgets/WidgetRegistry.ts`), shown as badges in Settings › Modules.

No Orchard Core source code, assets or text are included in Jevallene.

## Libraries

Runtime dependencies keep their own licenses, listed in `package.json` and `src-tauri/Cargo.toml`
(Tauri, React, lucide-react, the `windows` crate, rusqlite, reqwest and the others).
