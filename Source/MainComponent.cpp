#include "MainComponent.h"
#include "UI/LayoutUtils.h"
#include "juce_gui_basics/juce_gui_basics.h"

namespace fretmaxer {
MainComponent::MainComponent() {
  addAndMakeVisible(header_);
  addAndMakeVisible(body_);
  addAndMakeVisible(footer_);

  auto size = layout::getProportionalScreenSize(0.75f, 0.75f);
  setSize(size.getWidth(), size.getHeight());
}

void MainComponent::resized() {
  auto area = getLocalBounds();

  header_.setBounds(area.removeFromTop(area.proportionOfHeight(0.10f)));
  footer_.setBounds(area.removeFromBottom(area.proportionOfHeight(0.10f)));
  body_.setBounds(area);
}

BodyComponent::BodyComponent() {}

FooterComponent::FooterComponent() {
  addAndMakeVisible(label_);
  label_.setText("Fretmaxer, your guitar assistant..",
                 juce::NotificationType::dontSendNotification);
  label_.setJustificationType(juce::Justification::centred);
}

HeaderComponent::HeaderComponent() {
  configureButton(homeButton_, ViewMode::Home);
  configureButton(plotButton_, ViewMode::BendVibrato);
  configureButton(tunerButton_, ViewMode::Tuner);
}

void HeaderComponent::configureButton(juce::Button &b, ViewMode mode) {
  b.onClick = [this, mode] {
    DBG("changing the mode to " << static_cast<int>() << "\n");
    setActiveMode(mode);
  };
  b.setColour(juce::TextButton::buttonColourId, juce::Colour(0xff1e232b));
  b.setColour(juce::TextButton::buttonOnColourId, juce::Colour(0xff2d6cdf));
  b.setColour(juce::TextButton::textColourOffId, juce::Colour(0xffb4becb));
  b.setColour(juce::TextButton::textColourOnId, juce::Colours::white);
  addAndMakeVisible(b);
}

void HeaderComponent::resized() {
  auto area = getLocalBounds().reduced(12, 6);

  constexpr int buttonWidth = 92;
  constexpr int gap = 6;
  const int totalWidth = (buttonWidth * 3) + (gap * 2);

  auto switcherArea = area.withSizeKeepingCentre(totalWidth, area.getHeight());

  homeButton_.setBounds(switcherArea.removeFromLeft(buttonWidth));
  switcherArea.removeFromLeft(gap);

  plotButton_.setBounds(switcherArea.removeFromLeft(buttonWidth));
  switcherArea.removeFromLeft(gap);

  tunerButton_.setBounds(switcherArea.removeFromLeft(buttonWidth));
}

void HeaderComponent::setActiveMode(ViewMode newMode) {
  currentMode_ = newMode;
}

void BodyComponent::resized() {}

void FooterComponent::resized() {
  label_.setBounds(getLocalBounds().reduced(10, 0));
}

void FooterComponent::paint(juce::Graphics &g) {
  auto bounds = getLocalBounds().toFloat();
  g.fillAll(juce::Colour(0xff111418));
  g.setColour(juce::Colour(0xff262c35));
  g.drawLine(0.0f, 0.5f, bounds.getWidth(), 0.5f, 1.0f);
}
} // namespace fretmaxer