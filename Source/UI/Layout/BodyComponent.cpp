#include "UI/Layout/BodyComponent.h"

namespace fretmaxer {
BodyComponent::BodyComponent(PitchState &pitchState)
    : tunerView_(pitchState), bendVibratoView_(pitchState) {
  activeView_ = &homeView_;
  addAndMakeVisible(homeView_);
  addChildComponent(tunerView_);
  addChildComponent(bendVibratoView_);
}

void BodyComponent::resized() {
  const auto bounds = getLocalBounds();
  homeView_.setBounds(bounds);
  tunerView_.setBounds(bounds);
  bendVibratoView_.setBounds(bounds);
}

void BodyComponent::renderAccordingToMode(ViewMode mode) {
  juce::Component *newView = getViewForMode(mode);

  if (!newView || activeView_ == newView) {
    return;
  }
  if (activeView_) {
    activeView_->setVisible(false);
  }
  activeView_ = newView;
  activeView_->setVisible(true);
}

juce::Component *BodyComponent::getViewForMode(ViewMode mode) {
  switch (mode) {
  case ViewMode::Home:
    return &homeView_;
  case ViewMode::Tuner:
    return &tunerView_;
  case ViewMode::BendVibrato:
    return &bendVibratoView_;
  }
  return nullptr;
}
} // namespace fretmaxer
