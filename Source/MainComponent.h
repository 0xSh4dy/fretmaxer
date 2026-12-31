#pragma once

#include "UI/FretmaxerLookAndFeel.h"
#include "UI/Layout/BodyComponent.h"
#include "UI/Layout/FooterComponent.h"
#include "UI/Layout/HeaderComponent.h"
#include "juce_audio_utils/juce_audio_utils.h"
#include "juce_graphics/juce_graphics.h"

namespace fretmaxer {
class MainComponent : public juce::AudioAppComponent {
public:
  MainComponent();
  ~MainComponent() override;

  void resized() override;
  void paint(juce::Graphics &g) override;
  void prepareToPlay(int samplesPerBlockExpected, double sampleRate) override;
  void
  getNextAudioBlock(const juce::AudioSourceChannelInfo &bufferToFill) override;
  void releaseResources() override;

private:
  FretmaxerLookAndFeel lookAndFeel_;

  HeaderComponent header_;
  BodyComponent body_;
  FooterComponent footer_;
};
} // namespace fretmaxer
