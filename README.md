An attempt to learn audio programming.

## License

Copyright (C) 2026 0xSh4dy

This project is licensed under the GNU Affero General Public License v3.0 (AGPLv3) — see [LICENSE](LICENSE).

It uses the [JUCE](https://juce.com) framework, included as a git submodule in `JUCE/` and licensed under the AGPLv3 (see `JUCE/LICENSE.md`).

## Building

Requirements: Git, CMake 3.22+, and a C++17 compiler.

Clone the repository with the JUCE submodule:

```sh
git clone --recurse-submodules git@github.com:0xSh4dy/fretmaxer.git
cd fretmaxer
```

If you already cloned without submodules, run:

```sh
git submodule update --init --recursive
```

### Linux dependencies (Ubuntu/Debian)

```sh
sudo apt update
sudo apt install libasound2-dev libjack-jackd2-dev ladspa-sdk \
    libcurl4-openssl-dev libfreetype-dev libfontconfig1-dev \
    libx11-dev libxcomposite-dev libxcursor-dev libxext-dev \
    libxinerama-dev libxrandr-dev libxrender-dev libxi-dev \
    libwebkit2gtk-4.1-dev libegl-dev libglu1-mesa-dev mesa-common-dev
```

See `JUCE/docs/Linux Dependencies.md` for more details.

### Configure and build

```sh
cmake -B build -DCMAKE_BUILD_TYPE=Debug
cmake --build build --parallel
```

For a release build, use `-DCMAKE_BUILD_TYPE=Release` instead.

Run on Linux:

```sh
./build/Fretmaxer_artefacts/debug/fretmaxer
```