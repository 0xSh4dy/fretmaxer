#pragma once

#include "Constants.h"

#include <juce_core/juce_core.h>

#include <algorithm>
#include <array>
#include <cstddef>
namespace fretmaxer {
template <typename T, const size_t N> class SPSCRingBuffer {
public:
  SPSCRingBuffer() : fifo_(N) {}

  int write(int count, const T *data) {
    int startIndex1, startIndex2;
    int blockSize1, blockSize2;

    if (!data || count <= 0) {
      return 0;
    }
    fifo_.prepareToWrite(count, startIndex1, blockSize1, startIndex2,
                         blockSize2);

    if (blockSize1 > 0) {
      std::copy_n(data, blockSize1, buffer_.begin() + startIndex1);
    }
    if (blockSize2 > 0) {
      std::copy_n(&data[blockSize1], blockSize2, buffer_.begin() + startIndex2);
    }
    fifo_.finishedWrite(blockSize1 + blockSize2);
    return blockSize1 + blockSize2;
  }

  int read(int count, T *dest) {
    int startIndex1, startIndex2;
    int blockSize1, blockSize2;

    if (count == 0 || !dest) {
      return 0;
    }
    fifo_.prepareToRead(count, startIndex1, blockSize1, startIndex2,
                        blockSize2);
    if (blockSize1 > 0) {
      std::copy_n(buffer_.begin() + startIndex1, blockSize1, dest);
    }
    if (blockSize2 > 0) {
      std::copy_n(buffer_.begin() + startIndex2, blockSize2, &dest[blockSize1]);
    }
    fifo_.finishedRead(blockSize1 + blockSize2);
    return blockSize1 + blockSize2;
  }

private:
  juce::AbstractFifo fifo_;
  std::array<T, N> buffer_;
};

using DefaultAudioBuffer = SPSCRingBuffer<float,constants::kMaxSamples>;
} // namespace fretmaxer