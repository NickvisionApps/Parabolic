// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

// Source: https://github.com/bfraboni/FastGaussianBlur/blob/main/fast_gaussian_blur_template.h

#pragma once

#include <cmath>
#include <cassert>
#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <type_traits>

namespace oclero::qlementine {
enum class EdgePolicy {
  Extend,
  Crop,
};

namespace detail {
// 8 and 16-bit integer pixels are accumulated as integers, which is faster and exact.
template<typename T>
inline constexpr bool useIntegerAccumulator = std::is_integral_v<T> && sizeof(T) <= 2;

template<typename T>
using BlurAccumulator = std::conditional_t<useIntegerAccumulator<T>, std::int64_t, double>;

// Rounds to the nearest value when the pixel type is an integer, instead of truncating.
template<typename T>
T toPixel(const double value) {
  if constexpr (std::is_integral_v<T>) {
    return static_cast<T>(std::llround(value));
  } else {
    return static_cast<T>(value);
  }
}

template<typename T>
T roundedDivide(const BlurAccumulator<T> sum, const BlurAccumulator<T> count) {
  if constexpr (useIntegerAccumulator<T>) {
    const auto halfCount = count / 2;
    return static_cast<T>((sum >= 0 ? sum + halfCount : sum - halfCount) / count);
  } else {
    return toPixel<T>(sum / count);
  }
}

// Divides a sum by the box size (2r + 1), with rounding.
template<typename T>
class BoxAverage {
public:
  using Accumulator = BlurAccumulator<T>;

  explicit BoxAverage(const int r) {
    const auto size = static_cast<Accumulator>(2 * r + 1);
    if constexpr (useIntegerAccumulator<T>) {
      // Fixed-point multiplier, in 32.32 format.
      _factor = ((Accumulator{ 1 } << 32) + size / 2) / size;
    } else {
      _factor = 1. / size;
    }
  }

  T operator()(const Accumulator sum) const {
    if constexpr (useIntegerAccumulator<T>) {
      return static_cast<T>((sum * _factor + (Accumulator{ 1 } << 31)) >> 32);
    } else {
      return toPixel<T>(sum * _factor);
    }
  }

private:
  Accumulator _factor{};
};

// Sliding window with clamped indices, used when the kernel is wider than the row.
template<typename T, int C, EdgePolicy P>
void horizontal_blur_large_radius(
  const T* in, T* out, const int w, const int h, const int r, const int inStride, const int outStride) {
  using Accumulator = BlurAccumulator<T>;
  const BoxAverage<T> average(r);
  const auto clampIndex = [w](const int index) {
    return std::clamp(index, 0, w - 1);
  };

  for (int i = 0; i < h; ++i) {
    const T* inRow = in + static_cast<std::ptrdiff_t>(i) * inStride;
    T* outRow = out + static_cast<std::ptrdiff_t>(i) * outStride;

    for (int ch = 0; ch < C; ++ch) {
      // Window is [j - r, j + r].
      Accumulator val{ 0 };
      Accumulator count{ 0 };
      if constexpr (P == EdgePolicy::Extend) {
        for (int k = -r; k <= r; ++k) {
          val += static_cast<Accumulator>(inRow[clampIndex(k) * C + ch]);
        }
      } else {
        const auto last = std::min(r, w - 1);
        for (int k = 0; k <= last; ++k) {
          val += static_cast<Accumulator>(inRow[k * C + ch]);
        }
        count = static_cast<Accumulator>(last + 1);
      }

      for (int j = 0; j < w; ++j) {
        const auto added = j + r + 1;
        const auto removed = j - r;
        if constexpr (P == EdgePolicy::Extend) {
          outRow[j * C + ch] = average(val);
          val += static_cast<Accumulator>(inRow[clampIndex(added) * C + ch])
                 - static_cast<Accumulator>(inRow[clampIndex(removed) * C + ch]);
        } else {
          outRow[j * C + ch] = roundedDivide<T>(val, count);
          if (added < w) {
            val += static_cast<Accumulator>(inRow[added * C + ch]);
            ++count;
          }
          if (removed >= 0) {
            val -= static_cast<Accumulator>(inRow[removed * C + ch]);
            --count;
          }
        }
      }
    }
  }
}
} // namespace detail

// Strides are measured in T elements, not bytes.
template<typename T, int C, EdgePolicy P = EdgePolicy::Extend>
void horizontal_blur(
  const T* in, T* out, const int w, const int h, const int r, const int inStride, const int outStride) {
  if (w <= 0 || h <= 0)
    return;

  // The fast path below reads and writes out of the row when the kernel is wider than the row.
  if (w <= 2 * r) {
    detail::horizontal_blur_large_radius<T, C, P>(in, out, w, h, r, inStride, outStride);
    return;
  }

  using Accumulator = detail::BlurAccumulator<T>;
  const detail::BoxAverage<T> average(r);
  for (int i = 0; i < h; i++) {
    const auto* inRow = in + static_cast<std::ptrdiff_t>(i) * inStride;
    auto* outRow = out + static_cast<std::ptrdiff_t>(i) * outStride;
    int ti = 0;
    int li = 0;
    int ri = r;
    [[maybe_unused]] std::array<Accumulator, C> fv{}, lv{}; // Unused with Crop policy.
    std::array<Accumulator, C> val{};

    if constexpr (P == EdgePolicy::Extend) {
      for (int ch = 0; ch < C; ++ch) {
        fv[ch] = static_cast<Accumulator>(inRow[ti * C + ch]);
        lv[ch] = static_cast<Accumulator>(inRow[(ti + w - 1) * C + ch]);
        val[ch] = static_cast<Accumulator>(r + 1) * fv[ch];
      }
    }

    // initial accumulation
    for (int j = 0; j < r; j++) {
      for (int ch = 0; ch < C; ++ch) {
        val[ch] += static_cast<Accumulator>(inRow[(ti + j) * C + ch]);
      }
    }

    // left border - filter kernel is incomplete
    for (int j = 0; j <= r; j++, ri++, ti++) {
      for (int ch = 0; ch < C; ++ch) {
        val[ch] += static_cast<Accumulator>(inRow[ri * C + ch]);
        if constexpr (P == EdgePolicy::Extend) {
          val[ch] -= fv[ch];
          outRow[ti * C + ch] = average(val[ch]);
        } else {
          outRow[ti * C + ch] = detail::roundedDivide<T>(val[ch], static_cast<Accumulator>(r + j + 1));
        }
      }
    }

    // center of the image - filter kernel is complete
    for (int j = r + 1; j < w - r; j++, ri++, ti++, li++) {
      for (int ch = 0; ch < C; ++ch) {
        val[ch] += static_cast<Accumulator>(inRow[ri * C + ch]) - static_cast<Accumulator>(inRow[li * C + ch]);
        outRow[ti * C + ch] = average(val[ch]);
      }
    }

    // right border - filter kernel is incomplete
    for (int j = w - r; j < w; j++, ti++, li++) {
      for (int ch = 0; ch < C; ++ch) {
        val[ch] -= static_cast<Accumulator>(inRow[li * C + ch]);
        if constexpr (P == EdgePolicy::Extend) {
          val[ch] += lv[ch];
          outRow[ti * C + ch] = average(val[ch]);
        } else {
          outRow[ti * C + ch] = detail::roundedDivide<T>(val[ch], static_cast<Accumulator>(r + w - j));
        }
      }
    }
  }
}

template<typename T, int C, EdgePolicy P = EdgePolicy::Extend>
void horizontal_blur(const T* in, T* out, const int w, const int h, const int r) {
  horizontal_blur<T, C, P>(in, out, w, h, r, w * C, w * C);
}

template<typename T>
void horizontal_blur(const T* in, T* out, const int w, const int h, const int channelCount, const int r) {
  switch (channelCount) {
    case 1:
      horizontal_blur<T, 1>(in, out, w, h, r);
      break;
    case 2:
      horizontal_blur<T, 2>(in, out, w, h, r);
      break;
    case 3:
      horizontal_blur<T, 3>(in, out, w, h, r);
      break;
    case 4:
      horizontal_blur<T, 4>(in, out, w, h, r);
      break;
    default:
      assert(((void) "Number of channels not supported", false)); // NOLINT
      break;
  }
}

template<typename T>
void horizontal_blur(const T* in, T* out, const int w, const int h, const int channelCount, const int r,
  const int inStride, const int outStride) {
  switch (channelCount) {
    case 1:
      horizontal_blur<T, 1>(in, out, w, h, r, inStride, outStride);
      break;
    case 2:
      horizontal_blur<T, 2>(in, out, w, h, r, inStride, outStride);
      break;
    case 3:
      horizontal_blur<T, 3>(in, out, w, h, r, inStride, outStride);
      break;
    case 4:
      horizontal_blur<T, 4>(in, out, w, h, r, inStride, outStride);
      break;
    default:
      assert(((void) "Number of channels not supported", false)); // NOLINT
      break;
  }
}

// Strides are measured in T elements, not bytes.
template<typename T, int C>
void flip_block(const T* in, T* out, const int w, const int h, const int inStride, const int outStride) {
  constexpr int block = 256 / C;
  for (int x = 0; x < w; x += block) {
    for (int y = 0; y < h; y += block) {
      const auto endX = std::min(w, x + block);
      const auto endY = std::min(h, y + block);
      for (auto xx = x; xx < endX; ++xx) {
        for (auto yy = y; yy < endY; ++yy) {
          const T* p = in + static_cast<std::ptrdiff_t>(yy) * inStride + xx * C;
          T* q = out + static_cast<std::ptrdiff_t>(xx) * outStride + yy * C;
          for (int k = 0; k < C; k++) {
            q[k] = p[k];
          }
        }
      }
    }
  }
}

template<typename T, int C>
void flip_block(const T* in, T* out, const int w, const int h) {
  flip_block<T, C>(in, out, w, h, w * C, h * C);
}

template<typename T>
void flip_block(const T* in, T* out, const int w, const int h, const int channelCount) {
  switch (channelCount) {
    case 1:
      flip_block<T, 1>(in, out, w, h);
      break;
    case 2:
      flip_block<T, 2>(in, out, w, h);
      break;
    case 3:
      flip_block<T, 3>(in, out, w, h);
      break;
    case 4:
      flip_block<T, 4>(in, out, w, h);
      break;
    default:
      assert(((void) "Number of channels not supported", false)); // NOLINT
      break;
  }
}

template<typename T>
void flip_block(
  const T* in, T* out, const int w, const int h, const int channelCount, const int inStride, const int outStride) {
  switch (channelCount) {
    case 1:
      flip_block<T, 1>(in, out, w, h, inStride, outStride);
      break;
    case 2:
      flip_block<T, 2>(in, out, w, h, inStride, outStride);
      break;
    case 3:
      flip_block<T, 3>(in, out, w, h, inStride, outStride);
      break;
    case 4:
      flip_block<T, 4>(in, out, w, h, inStride, outStride);
      break;
    default:
      assert(((void) "Number of channels not supported", false)); // NOLINT
      break;
  }
}

inline void sigma_to_box_radius(int* boxes, const double sigma, const int passCount) {
  // ideal filter width
  double wi = std::sqrt((12 * sigma * sigma / passCount) + 1);
  int wl = int(wi); // no need std::floor
  if (wl % 2 == 0)
    wl--;
  int wu = wl + 2;

  double mi = (12 * sigma * sigma - passCount * wl * wl - 4 * passCount * wl - 3 * passCount) / (-4 * wl - 4);
  const auto m = static_cast<int>(std::lround(mi));

  for (int i = 0; i < passCount; i++) {
    boxes[i] = ((i < m ? wl : wu) - 1) / 2;
  }
}

template<typename T, unsigned int N>
void fast_gaussian_blur(T*& in, T*& out, const int w, const int h, const int channelCount, const double sigma) {
  // compute box kernel sizes
  std::array<int, N> boxes;
  sigma_to_box_radius(boxes.data(), sigma, N);

  // perform N horizontal blur passes
  for (unsigned int i = 0; i < N; ++i) {
    horizontal_blur(in, out, w, h, channelCount, boxes[i]);
    std::swap(in, out);
  }

  // flip buffer
  flip_block(in, out, w, h, channelCount);
  std::swap(in, out);

  // perform N horizontal blur passes on flipped image
  for (unsigned int i = 0; i < N; ++i) {
    horizontal_blur(in, out, h, w, channelCount, boxes[i]);
    std::swap(in, out);
  }

  // flip buffer
  flip_block(in, out, h, w, channelCount);
}

template<typename T>
void fast_gaussian_blur(T*& in, T*& out, const int w, const int h, const int channelCount, const double sigma) {
  // compute box kernel sizes
  std::array<int, 3> boxes{};
  sigma_to_box_radius(boxes.data(), sigma, 3);

  // perform 3 horizontal blur passes
  horizontal_blur(in, out, w, h, channelCount, boxes[0]);
  horizontal_blur(out, in, w, h, channelCount, boxes[1]);
  horizontal_blur(in, out, w, h, channelCount, boxes[2]);

  // flip buffer
  flip_block(out, in, w, h, channelCount);

  // perform 3 horizontal blur passes on flipped image
  horizontal_blur(in, out, h, w, channelCount, boxes[0]);
  horizontal_blur(out, in, h, w, channelCount, boxes[1]);
  horizontal_blur(in, out, h, w, channelCount, boxes[2]);

  // flip buffer
  flip_block(out, in, h, w, channelCount);

  // swap pointers to get result in the output buffer
  std::swap(in, out);
}

template<typename T>
void fast_gaussian_blur(
  T*& in, T*& out, const int w, const int h, const int channelCount, const double sigma, const unsigned int passCount) {
  switch (passCount) {
    case 1:
      fast_gaussian_blur<T, 1>(in, out, w, h, channelCount, sigma);
      break;
    case 2:
      fast_gaussian_blur<T, 2>(in, out, w, h, channelCount, sigma);
      break;
    case 3:
      // specialized 3 passes version
      fast_gaussian_blur<T>(in, out, w, h, channelCount, sigma);
      break;
    case 4:
      fast_gaussian_blur<T, 4>(in, out, w, h, channelCount, sigma);
      break;
    case 5:
      fast_gaussian_blur<T, 5>(in, out, w, h, channelCount, sigma);
      break;
    case 6:
      fast_gaussian_blur<T, 6>(in, out, w, h, channelCount, sigma);
      break;
    case 7:
      fast_gaussian_blur<T, 7>(in, out, w, h, channelCount, sigma);
      break;
    case 8:
      fast_gaussian_blur<T, 8>(in, out, w, h, channelCount, sigma);
      break;
    case 9:
      fast_gaussian_blur<T, 9>(in, out, w, h, channelCount, sigma);
      break;
    case 10:
      fast_gaussian_blur<T, 10>(in, out, w, h, channelCount, sigma);
      break;
    default:
      assert(((void) "Number of passes not supported", false)); // NOLINT
      break;
  }
}

// Source: https://stackoverflow.com/questions/21984405/relation-between-sigma-and-radius-on-the-gaussian-blur
constexpr auto pixelToSigma = 2.329; // std::sqrt(2 * std::log(255)) - 1;
} // namespace oclero::qlementine
