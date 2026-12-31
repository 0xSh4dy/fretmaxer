#include "MainComponent.h"
#include "UI/LayoutUtils.h"
#include "UI/Theme.h"
#include "juce_gui_basics/juce_gui_basics.h"

namespace fretmaxer {
MainComponent::MainComponent() {
  setLookAndFeel(&lookAndFeel_);
  setOpaque(true);

  addAndMakeVisible(header_);
  addAndMakeVisible(body_);
  addAndMakeVisible(footer_);

  header_.setButtonClickCallback(
      [&](ViewMode mode) { body_.renderAccordingToMode(mode); });
  auto size = layout::getProportionalScreenSize(0.75f, 0.75f);
  setSize(size.getWidth(), size.getHeight());
}

MainComponent::~MainComponent() { setLookAndFeel(nullptr); }

void MainComponent::paint(juce::Graphics &g) { g.fillAll(theme::ink); }

void MainComponent::resized() {
  auto area = getLocalBounds();

  const int headerHeight =
      juce::jlimit(72, 102, juce::roundToInt(area.getHeight() * 0.115f));
  const int footerHeight =
      juce::jlimit(48, 64, juce::roundToInt(area.getHeight() * 0.075f));

  header_.setBounds(area.removeFromTop(headerHeight));
  footer_.setBounds(area.removeFromBottom(footerHeight));
  body_.setBounds(area);
}

void MainComponent::prepareToPlay(int samplesPerBlockExpected,
                                  double sampleRate) {}
void MainComponent::getNextAudioBlock(
    const juce::AudioSourceChannelInfo &bufferToFill) {}
void MainComponent::releaseResources() {}
} // namespace fretmaxer
