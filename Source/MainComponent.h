#pragma once

#include "UI/FretmaxerLookAndFeel.h"
#include "UI/Layout/BodyComponent.h"
#include "UI/Layout/FooterComponent.h"
#include "UI/Layout/HeaderComponent.h"
#include "juce_graphics/juce_graphics.h"
#include "juce_gui_basics/juce_gui_basics.h"

namespace fretmaxer {
class MainComponent : public juce::Component {
public:
  MainComponent();
  ~MainComponent() override;

  void resized() override;
  void paint(juce::Graphics &g) override;

private:
  FretmaxerLookAndFeel lookAndFeel_;

  HeaderComponent header_;
  BodyComponent body_;
  FooterComponent footer_;
};
} // namespace fretmaxer
