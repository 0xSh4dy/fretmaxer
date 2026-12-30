#pragma once

#include "juce_core/juce_core.h"

#define LOG(textToWrite)                                                     \
  do {                                                                       \
    juce::String fretmaxerLogString;                                         \
    fretmaxerLogString << textToWrite;                                       \
    juce::Logger::writeToLog(fretmaxerLogString);                            \
  } while (false)
