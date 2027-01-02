#pragma once

#include "Audio/PitchState.h"

#include "juce_events/juce_events.h"
#include "juce_gui_basics/juce_gui_basics.h"

#include <memory>

namespace fretmaxer {
class TuningSelector final : public juce::Component {
public:
  TuningSelector();

  void paint(juce::Graphics &g) override;
  void resized() override;

private:
  juce::ComboBox combo_;
  juce::Rectangle<int> comboBounds_;
};

class CurrentNoteView final : public juce::Component {
public:
  void setNote(juce::String note, juce::String octave, juce::String label,
               int activeString);

  void paint(juce::Graphics &g) override;

private:
  juce::String noteName_{"A"};
  juce::String octave_{"2"};
  juce::String stringLabel_{"5th string open"};
  int activeString_ = 4;
};

class PitchMeterView final : public juce::Component {
public:
  void setPitch(float frequencyHz, float targetHz, juce::String noteLabel);

  void paint(juce::Graphics &g) override;

private:
  float frequency_{112.4f};
  float targetFrequency_{110.0f};
  juce::String noteLabel_{"A2"};
};

class TunerView : public juce::Component, juce::Timer {
public:
  TunerView(PitchState &pitchState);
  ~TunerView() override;

  void paint(juce::Graphics &g) override;
  void resized() override;

private:
  void timerCallback() override;
  std::unique_ptr<TuningSelector> tuningSelector_;
  std::unique_ptr<CurrentNoteView> currentNoteView_;
  std::unique_ptr<PitchMeterView> pitchMeterView_;

  PitchState &pitchState_;

  JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(TunerView)
};
} // namespace fretmaxer
