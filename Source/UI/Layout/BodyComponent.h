#pragma once

#include "UI/Layout/ViewMode.h"
#include "UI/Views/BendVibratoView.h"
#include "UI/Views/HomeView.h"
#include "UI/Views/TunerView.h"
#include "Audio/PitchState.h"

#include "juce_gui_basics/juce_gui_basics.h"

namespace fretmaxer {
class BodyComponent : public juce::Component {
public:
  BodyComponent(PitchState &pitchState);
  void resized() override;
  void renderAccordingToMode(ViewMode mode);

private:
  juce::Component *getViewForMode(ViewMode mode);
  HomeView homeView_;
  TunerView tunerView_;
  BendVibratoView bendVibratoView_;
  juce::Component *activeView_ = nullptr;
  JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(BodyComponent)
};
} // namespace fretmaxer
