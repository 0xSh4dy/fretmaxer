#pragma once

#include "juce_graphics/juce_graphics.h"
#include "juce_gui_basics/juce_gui_basics.h"

#include "UI/BendVibratoView.h"
#include "UI/FretmaxerLookAndFeel.h"
#include "UI/HomeView.h"
#include "UI/TunerView.h"

namespace fretmaxer {
enum class ViewMode {
  Home,
  Tuner,
  BendVibrato,
};

class HeaderComponent : public juce::Component {
  using ButtonClickCallback = std::function<void(ViewMode)>;

public:
  HeaderComponent();
  void resized() override;
  void paint(juce::Graphics &g) override;
  void setButtonClickCallback(ButtonClickCallback callback) {
    onButtonClicked_ = callback;
  }

private:
  void configureButton(juce::Button &b, ViewMode mode);
  ViewMode currentMode_ = ViewMode::Home;
  juce::TextButton homeButton_{"HOME"};
  juce::TextButton plotButton_{"BEND / VIB"};
  juce::TextButton tunerButton_{"TUNER"};

  juce::Rectangle<int> brandBounds_;
  juce::Rectangle<int> navTrackBounds_;
  juce::Rectangle<int> statusChipBounds_;
  ButtonClickCallback onButtonClicked_;

  JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(HeaderComponent)
};

class BodyComponent : public juce::Component {
public:
  BodyComponent();
  void resized() override;
  void renderAccordingToMode(ViewMode mode);

private:
  juce::Component *getViewForMode(ViewMode mode);
  HomeView homeView_;
  TunerView tunerView_;
  BendVibratoView bendVibratoView_;
  juce::Component* activeView_ = nullptr;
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
