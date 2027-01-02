# AGENTS.md

## Project

Fretmaxer is a desktop guitar-assistant app built with C++17 and the JUCE framework. It is a personal hobby project for learning audio programming. Current UI includes Home, Tuner, and Bend/Vibrato views.

## License

- This project is licensed under AGPL-3.0; see `LICENSE`.
- JUCE is included as a git submodule under `JUCE/` and is licensed under AGPLv3 or a commercial license (see `JUCE/LICENSE.md`).
- Do not add dependencies, code, or assets that are incompatible with AGPLv3.
- Keep `LICENSE` and the licensing section of `README.md` intact.

## Layout

- `Source/Main.cpp` — JUCE application entry point and main window.
- `Source/MainComponent.{h,cpp}` — header/body/footer shell and view switching.
- `Source/Log.h` — `LOG(...)` macro wrapper around `juce::Logger`.
- `Source/UI/HomeView.{h,cpp}` — custom-painted home screen.
- `Source/UI/Theme.h` — shared colours and font helper (`fretmaxer::theme`).
- `Source/UI/FretmaxerLookAndFeel.h` — custom button drawing.
- `Source/UI/LayoutUtils.h` — screen-size helpers.
- `Source/UI/TunerView.{h,cpp}` — tuner screen: tuning selector, current note/guitar view, and pitch meter (dummy display values; no pitch detection yet).
- `Source/UI/BendVibratoView.{h,cpp}` — placeholder view.
- `JUCE/` — JUCE submodule; do not edit unless the task requires it.

## Build

```sh
git submodule update --init --recursive
cmake -B build -DCMAKE_BUILD_TYPE=Debug
cmake --build build --parallel
```

Run on Linux: `./build/Fretmaxer_artefacts/Debug/fretmaxer`.

If new source files are added, register them in `target_sources` in `CMakeLists.txt`.

## Conventions

- C++17, JUCE types fully qualified (e.g. `juce::Component`); `DONT_SET_USING_JUCE_NAMESPACE=1` is set.
- All app code lives in `namespace fretmaxer`; UI helpers in `namespace fretmaxer::theme` / `fretmaxer::layout`.
- 2-space indentation, 80-column-ish wrapping, trailing underscores for private members (`fileLogger_`, `mainWindow_`).
- Class definitions must live in header files; keep method implementations in `.cpp` files.
- Use palette constants and `theme::uiFont(...)` from `Source/UI/Theme.h` rather than hard-coded colours/fonts where practical.
- Use the `LOG(...)` macro from `Source/Log.h` for logging.
- Do not include the generated `JuceHeader.h` — it pulls in too many modules/dependencies. Include only the specific JUCE module headers needed (e.g. `juce_gui_basics/juce_gui_basics.h`).
- UI is drawn procedurally with `juce::Graphics`; avoid adding binary assets unless necessary.
- Follow JUCE component ownership patterns (`addAndMakeVisible`, `setContentOwned`, etc.).

## Testing and checks

- There is no automated test suite or linter configured.
- Verify changes by building successfully and launching the app to check the affected UI.
- Do not commit `build/`, `.cache/`, `compile_commands.json`, or `.gdb_history` (already gitignored).
