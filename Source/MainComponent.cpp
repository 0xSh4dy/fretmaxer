#include "MainComponent.h"
#include "Log.h"
#include "UI/LayoutUtils.h"
#include "UI/Theme.h"
#include "juce_core/juce_core.h"

namespace fretmaxer {
MainComponent::MainComponent()
    : body_(pitchState_),
      pitchDetectorThread_(audioBuffReadyEvent_, ringBuffer_, pitchState_) {
  setLookAndFeel(&lookAndFeel_);
  setOpaque(true);

  addAndMakeVisible(header_);
  addAndMakeVisible(body_);
  addAndMakeVisible(footer_);

  header_.setButtonClickCallback(
      [&](ViewMode mode) { body_.renderAccordingToMode(mode); });
  auto size = layout::getProportionalScreenSize(0.75f, 0.75f);
  setSize(size.getWidth(), size.getHeight());
  setAudioChannels(1, 0);
}

MainComponent::~MainComponent() {
  setLookAndFeel(nullptr);
  shutdownAudio();
}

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
                                  double sampleRate) {
  juce::ignoreUnused(samplesPerBlockExpected);
  sampleRate_ = sampleRate;
  pitchDetectorThread_.setSampleRate(sampleRate_);
  bool retval = pitchDetectorThread_.startThread();
  LOG("startThread returned " << (int)retval << "\n");
}

void MainComponent::getNextAudioBlock(
    const juce::AudioSourceChannelInfo &bufferToFill) {
  auto *buffer = bufferToFill.buffer;
  int startSample = bufferToFill.startSample;
  int numSamples = bufferToFill.numSamples;
  auto *samples = buffer->getReadPointer(0);
  int nWritten = ringBuffer_.write(numSamples, &samples[startSample]);
  if (nWritten == 0) {
    LOG("Failed to write audio samples to the ring buffer\n");
  }
  audioBuffReadyEvent_.signal();
}
void MainComponent::releaseResources() {
  pitchDetectorThread_.stopThread(1000);
}
} // namespace fretmaxer
