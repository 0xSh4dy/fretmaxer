#include "PitchDetector.h"
#include "Constants.h"
#include "Log.h"
#include "juce_core/juce_core.h"

#include <array>
#include <cstddef>
namespace fretmaxer {
void PitchDetectorThread::run() {
  LOG("Pitch detection thread started\n");
  std::array<float, constants::kAnalysisWindowSize> analysisWindow;
  int nElements = 0;

  while (!threadShouldExit()) {
    audioBuffReadyEvent_.wait(100);
    if (threadShouldExit()) {
      break;
    }
    int remaining = constants::kAnalysisWindowSize - nElements;
    int nRead = audioBuffer_.read(remaining, analysisWindow.data() + nElements);
    if (nRead == 0) {
      continue;
    }
    nElements += nRead;
    if (nElements == constants::kAnalysisWindowSize) {
      runPitchDetection(analysisWindow.data());
      nElements = 0;
    }
  }
}

void PitchDetectorThread::runPitchDetection(float *samples) {
  constexpr std::size_t w = constants::kAnalysisWindowSize;
  constexpr std::size_t tau_max = w / 2;
  juce::Array<float> nsdfValues;

  LOG("Running Mc Leod pitch detection algorithm\n");
  for (std::size_t tau = 0; tau <= tau_max; tau++) {
    double acf = computeAutocorrelation(w, tau, samples);
    double normFactor = computeNormFactor(w, tau, samples);
    // double nsdf = 2 * acf / normFactor;
    double nsdf = normFactor>0.0?2*acf/normFactor:0.0;
    nsdfValues.add(nsdf);
  }

  LOG("NSDF values computed\n");
  std::size_t startTau = 1;
  while (startTau <= tau_max && nsdfValues[startTau] > 0.0) {
    ++startTau;
  }

  std::size_t effectiveEnd = tau_max;
  while (effectiveEnd > startTau && nsdfValues[effectiveEnd] > 0.0) {
    --effectiveEnd;
  }

  std::size_t tau = startTau;
  juce::Array<std::size_t> tauAtMaxima;

  while (tau <= effectiveEnd) {
    if (nsdfValues[tau] > 0.0) {
      double currentMaxNsdf = -1.0;
      std::size_t currentMaxTau = tau;

      while (tau <= effectiveEnd && nsdfValues[tau] > 0.0) {
        if (nsdfValues[tau] > currentMaxNsdf) {
          currentMaxNsdf = nsdfValues[tau];
          currentMaxTau = tau;
        }
        ++tau;
      }

      if (currentMaxTau > 0 && currentMaxTau < tau_max) {
        tauAtMaxima.add(currentMaxTau);
      }
    } else {
      ++tau;
    }
  }

  double nsdfRefinedMax = 0.0;
  struct RefinedMaxima {
    double tau;
    double nsdf;
  };
  juce::Array<RefinedMaxima> refinedMaximas;

  for (int i = 0; i < tauAtMaxima.size(); i++) {
    tau = tauAtMaxima[i];
    double denom =
        2.0 * (nsdfValues[tau - 1] - 2 * nsdfValues[tau] + nsdfValues[tau + 1]);
    double numer = nsdfValues[tau - 1] - nsdfValues[tau + 1];

    double delta = (std::abs(denom) > 1e-12) ? numer / denom : 0.0;
    double tauRefined = tau + delta;
    double nsdfRefined = nsdfValues[tau] - delta * numer / 4;
    nsdfRefinedMax =
        nsdfRefinedMax > nsdfRefined ? nsdfRefinedMax : nsdfRefined;
    refinedMaximas.add(RefinedMaxima{tauRefined, nsdfRefined});
  }
  double threshold = 0.93 * nsdfRefinedMax;
  for (RefinedMaxima refinedMaxima : refinedMaximas) {
    if (refinedMaxima.nsdf >= threshold) {
      float detectedPitch = sampleRate_ / refinedMaxima.tau;
      LOG("Pitch detected " << detectedPitch << " Hz\n");
      pitchState_.setPitch(detectedPitch);
      break;
    }
  }
}

double PitchDetectorThread::computeAutocorrelation(int w, int tau, float *x) {
  double result = 0;
  for (int j = 0; j <= w - 1 - tau; j++) {
    result += x[j] * x[j + tau];
  }
  return result;
}

double PitchDetectorThread::computeNormFactor(int w, int tau, float *x) {
  double result = 0;
  for (int j = 0; j <= w - 1 - tau; j++) {
    result += x[j] * x[j];
    result += x[j + tau] * x[j + tau];
  }
  return result;
}
} // namespace fretmaxer