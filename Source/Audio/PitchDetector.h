#pragma once

#include "juce_core/juce_core.h"
namespace fretmaxer {
class PitchDetectorThread : public juce::Thread {
  void run() override;
};
} // namespace fretmaxer