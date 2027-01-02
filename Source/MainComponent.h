#pragma once

#include "UI/FretmaxerLookAndFeel.h"
#include "UI/Layout/BodyComponent.h"
#include "UI/Layout/FooterComponent.h"
#include "UI/Layout/HeaderComponent.h"
#include "Audio/PitchState.h"
#include "Audio/SPSCRingBuffer.h"
#include "Audio/PitchDetector.h"

#include "juce_audio_utils/juce_audio_utils.h"
#include "juce_core/juce_core.h"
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
  juce::WaitableEvent audioBuffReadyEvent_;
  DefaultAudioBuffer ringBuffer_;
  PitchDetectorThread pitchDetectorThread_;
  PitchState pitchState_;
  double sampleRate_;
};
} // namespace fretmaxer
