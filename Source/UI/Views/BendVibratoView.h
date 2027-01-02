#pragma once

#include "Audio/PitchState.h"

#include "juce_events/juce_events.h"
#include "juce_graphics/juce_graphics.h"
#include "juce_gui_basics/juce_gui_basics.h"

#include <array>

namespace fretmaxer {
inline constexpr size_t kMaxPitchValues = 256;

class FrequencyPlot final : public juce::Component, private juce::Timer {
public:
  FrequencyPlot(PitchState &pitchState);
  ~FrequencyPlot();
  void resized() override;
  void paint(juce::Graphics &g) override;
  void timerCallback() override;

private:
  std::array<float, kMaxPitchValues> pitchValues_{};
  size_t writeIndex_ = 0;
  PitchState &pitchState_;
};

class BendVibratoView final : public juce::Component {
public:
  BendVibratoView(PitchState &pitchState);
  void resized() override;

private:
  FrequencyPlot frequencyPlot_;
};

} // namespace fretmaxer