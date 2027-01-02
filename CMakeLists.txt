cmake_minimum_required(VERSION 3.22)
project(MyJuceApp VERSION 0.1.0)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

add_subdirectory(JUCE)

juce_add_gui_app(Fretmaxer
    PRODUCT_NAME "fretmaxer"
)

target_sources(Fretmaxer PRIVATE
    Source/Main.cpp
    Source/MainComponent.cpp
    Source/UI/Layout/BodyComponent.cpp
    Source/UI/Layout/FooterComponent.cpp
    Source/UI/Layout/HeaderComponent.cpp
    Source/UI/Views/BendVibratoView.cpp
    Source/UI/Views/HomeView.cpp
    Source/UI/Views/TunerView.cpp
    Source/Audio/PitchDetector.cpp
)

target_include_directories(Fretmaxer PRIVATE
    Source
)

target_compile_definitions(
    Fretmaxer
    PRIVATE
    DONT_SET_USING_JUCE_NAMESPACE=1
)

juce_generate_juce_header(Fretmaxer)

target_link_libraries(Fretmaxer PRIVATE
    juce::juce_gui_extra
    juce::juce_audio_utils
    juce::juce_recommended_config_flags
    juce::juce_recommended_lto_flags
    juce::juce_recommended_warning_flags
)