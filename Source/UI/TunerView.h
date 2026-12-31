#pragma once

#include "juce_gui_basics/juce_gui_basics.h"

#include <memory>

namespace fretmaxer {
class TunerView : public juce::Component {
public:
  TunerView();
  ~TunerView() override;

  void paint(juce::Graphics &g) override;
  void resized() override;

private:
  class TuningSelector;
  class CurrentNoteView;
  class PitchMeterView;

  std::unique_ptr<TuningSelector> tuningSelector_;
  std::unique_ptr<CurrentNoteView> currentNoteView_;
  std::unique_ptr<PitchMeterView> pitchMeterView_;

  JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(TunerView)
};
} // namespace fretmaxer
