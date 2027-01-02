#pragma once

#include <atomic>
namespace fretmaxer {
class PitchState {
public:
  void setPitch(float value) { frequency_.store(value); }
  float getPitch() { return frequency_.load(); }

private:
  std::atomic<float> frequency_{0.0f};
};
} // namespace fretmaxer