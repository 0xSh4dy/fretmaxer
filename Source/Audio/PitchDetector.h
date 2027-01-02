#pragma once

#include "PitchState.h"
#include "SPSCRingBuffer.h"

#include "juce_core/juce_core.h"

namespace fretmaxer {
class PitchDetectorThread : public juce::Thread {
public:
  PitchDetectorThread(juce::WaitableEvent &e, DefaultAudioBuffer &audioBuffer, PitchState &pitchState)
      : juce::Thread("Pitch detector thread"), audioBuffReadyEvent_(e),
        audioBuffer_(audioBuffer),pitchState_(pitchState) {}
  void run() override;
  void setSampleRate(double sampleRate) { sampleRate_ = sampleRate; }

private:
  void runPitchDetection(float *samples);
  double computeAutocorrelation(int w, int tau, float *x);
  double computeNormFactor(int w, int tau, float *x);
  juce::WaitableEvent &audioBuffReadyEvent_;
  DefaultAudioBuffer &audioBuffer_;
  PitchState &pitchState_;
  double sampleRate_;
};
} // namespace fretmaxer