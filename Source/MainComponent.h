#pragma once

#include "juce_core/system/juce_PlatformDefs.h"
#include "juce_graphics/juce_graphics.h"
#include "juce_gui_basics/juce_gui_basics.h"

#include "UI/BendVibratoView.h"
#include "UI/HomeView.h"
#include "UI/TunerView.h"

namespace fretmaxer {
enum class ViewMode {
  Home,
  Tuner,
  BendVibrato,
};

class HeaderComponent : public juce::Component {
public:
  HeaderComponent();
  void resized() override;
  void setActiveMode(ViewMode newMode);

private:
  void configureButton(juce::Button &b,ViewMode mode);

  ViewMode currentMode_ = ViewMode::Home;
  juce::TextButton homeButton_{"HOME"};
  juce::TextButton plotButton_{"PLOT"};
  juce::TextButton tunerButton_{"TUNER"};

  JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(HeaderComponent)
};

class BodyComponent : public juce::Component {
public:
  void resized() override;
  BodyComponent();

private:
  JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(BodyComponent);
};

class FooterComponent : public juce::Component {
public:
  FooterComponent();
  void resized() override;
  void paint(juce::Graphics &g) override;

private:
  juce::Label label_;
  JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(FooterComponent)
};

class MainComponent : public juce::Component {
public:
  MainComponent();
  ~MainComponent() override = default;

  void resized() override;

private:
  HomeView homeView_;
  TunerView tunerView_;
  BendVibratoView bendVibratoView_;

  HeaderComponent header_;
  BodyComponent body_;
  FooterComponent footer_;
};
} // namespace fretmaxer