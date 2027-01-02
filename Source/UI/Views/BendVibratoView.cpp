#include "BendVibratoView.h"
#include "UI/Theme.h"
#include "juce_core/juce_core.h"
#include "juce_graphics/juce_graphics.h"

#include <cmath>

namespace fretmaxer {
namespace {
constexpr float kMinMidi = 24.0f;
constexpr float kMaxMidi = 78.0f;
constexpr float kTimerHz = 60.0f;

void drawSoftShadow(juce::Graphics &g, juce::Rectangle<float> bounds,
                    float corner) {
  g.setColour(juce::Colours::black.withAlpha(0.22f));
  g.fillRoundedRectangle(bounds.translated(0.0f, 5.0f).reduced(4.0f, 0.0f),
                         corner);
  g.setColour(juce::Colours::black.withAlpha(0.14f));
  g.fillRoundedRectangle(bounds.translated(0.0f, 11.0f).reduced(12.0f, 0.0f),
                         corner);
}

void drawPanel(juce::Graphics &g, juce::Rectangle<float> bounds, float corner,
               juce::Colour top, juce::Colour bottom,
               juce::Colour borderColour) {
  g.setGradientFill(juce::ColourGradient::vertical(top, bounds.getY(), bottom,
                                                   bounds.getBottom()));
  g.fillRoundedRectangle(bounds, corner);
  g.setColour(borderColour);
  g.drawRoundedRectangle(bounds.reduced(0.5f), corner, 1.0f);
}

juce::String midiNoteName(float midiNote) {
  static const char *noteNames[] = {"C",  "C#", "D",  "D#", "E",  "F",
                                    "F#", "G",  "G#", "A",  "A#", "B"};
  const int rounded = juce::roundToInt(midiNote);
  const int pitchClass = ((rounded % 12) + 12) % 12;
  const int octave = rounded / 12 - 1;
  return juce::String(noteNames[pitchClass]) + juce::String(octave);
}

float frequencyToMidi(float frequency) {
  return 69.0f + 12.0f * std::log2(frequency / 440.0f);
}
} // namespace

FrequencyPlot::FrequencyPlot(PitchState &pitchState) : pitchState_(pitchState) {
  startTimerHz(static_cast<int>(kTimerHz));
}

FrequencyPlot::~FrequencyPlot() { stopTimer(); }

void FrequencyPlot::resized() {}

void FrequencyPlot::paint(juce::Graphics &g) {
  const auto fullBounds = getLocalBounds().toFloat();
  if (fullBounds.isEmpty())
    return;

  g.setGradientFill(juce::ColourGradient::vertical(
      juce::Colour(0xff0d141c), fullBounds.getY(), juce::Colour(0xff090e14),
      fullBounds.getBottom()));
  g.fillRect(fullBounds);

  g.setGradientFill(juce::ColourGradient(
      theme::amberDeep.withAlpha(0.055f),
      fullBounds.getX() + fullBounds.getWidth() * 0.12f, fullBounds.getBottom(),
      theme::amberDeep.withAlpha(0.0f),
      fullBounds.getX() + fullBounds.getWidth() * 0.12f +
          fullBounds.getHeight() * 0.75f,
      fullBounds.getBottom(), true));
  g.fillRect(fullBounds);

  g.setGradientFill(juce::ColourGradient(
      theme::teal.withAlpha(0.05f),
      fullBounds.getRight() - fullBounds.getWidth() * 0.10f,
      fullBounds.getBottom(), theme::teal.withAlpha(0.0f),
      fullBounds.getRight() - fullBounds.getWidth() * 0.10f +
          fullBounds.getHeight() * 0.65f,
      fullBounds.getBottom(), true));
  g.fillRect(fullBounds);

  const float padX =
      juce::jlimit(20.0f, 44.0f, fullBounds.getWidth() * 0.032f);
  const float padY =
      juce::jlimit(16.0f, 30.0f, fullBounds.getHeight() * 0.048f);
  const auto panelBounds = fullBounds.reduced(padX, padY);
  if (panelBounds.getWidth() < 220.0f || panelBounds.getHeight() < 180.0f)
    return;

  drawSoftShadow(g, panelBounds, 20.0f);
  drawPanel(g, panelBounds, 20.0f, juce::Colour(0xff151f29),
            juce::Colour(0xff101821), theme::borderSoft);

  auto content = panelBounds.reduced(24.0f, 18.0f);

  float latestPitch = 0.0f;
  for (size_t offset = 0; offset < kMaxPitchValues; ++offset) {
    const size_t index =
        (writeIndex_ + kMaxPitchValues - 1 - offset) % kMaxPitchValues;
    const float frequency = pitchValues_[index];
    if (frequency > 0.0f && std::isfinite(frequency)) {
      latestPitch = frequency;
      break;
    }
  }

  const bool hasPitch = latestPitch > 0.0f;
  const float chipWidth =
      juce::jlimit(150.0f, 190.0f, content.getWidth() * 0.26f);
  auto header = content.removeFromTop(42.0f);
  auto chip = header.removeFromRight(chipWidth)
                  .withSizeKeepingCentre(chipWidth, 32.0f);
  header.removeFromRight(12.0f);

  auto titleRow = header.removeFromTop(24.0f);
  g.setColour(theme::amber);
  g.fillRoundedRectangle(titleRow.getX(), titleRow.getCentreY() - 1.25f,
                         14.0f, 2.5f, 1.25f);
  g.setColour(theme::text);
  g.setFont(theme::uiFont(17.0f, true));
  g.drawText("PITCH CONTOUR", titleRow.withTrimmedLeft(22.0f),
             juce::Justification::centredLeft, false);
  g.setColour(theme::textMuted);
  g.setFont(theme::uiFont(8.5f, true));
  g.drawText("BEND & VIBRATO HISTORY", header.withTrimmedLeft(22.0f),
             juce::Justification::centredLeft, false);

  g.setColour(theme::surfaceHigh.withAlpha(0.88f));
  g.fillRoundedRectangle(chip, 16.0f);
  g.setColour(theme::border);
  g.drawRoundedRectangle(chip.reduced(0.5f), 16.0f, 1.0f);

  const auto dotColour = hasPitch ? theme::teal : theme::textDim;
  const auto dot = juce::Rectangle<float>(chip.getX() + 13.0f,
                                          chip.getCentreY() - 3.0f, 6.0f,
                                          6.0f);
  g.setColour(dotColour.withAlpha(0.22f));
  g.fillEllipse(dot.expanded(4.0f));
  g.setColour(dotColour);
  g.fillEllipse(dot);

  if (hasPitch) {
    g.setColour(theme::text);
    g.setFont(theme::uiFont(11.5f, true));
    g.drawText(midiNoteName(frequencyToMidi(latestPitch)),
               chip.withTrimmedLeft(24.0f).withWidth(44.0f),
               juce::Justification::centredLeft, false);
    g.setColour(theme::textMuted);
    g.setFont(theme::uiFont(10.0f, true));
    g.drawText(juce::String(latestPitch, 1) + " Hz",
               chip.withTrimmedLeft(72.0f).withTrimmedRight(12.0f),
               juce::Justification::centredRight, false);
  } else {
    g.setColour(theme::textMuted);
    g.setFont(theme::uiFont(10.0f, true));
    g.drawText("NO SIGNAL", chip.withTrimmedLeft(26.0f).withTrimmedRight(10.0f),
               juce::Justification::centredLeft, false);
  }

  content.removeFromTop(12.0f);
  auto chart = content;
  if (chart.getWidth() < 160.0f || chart.getHeight() < 120.0f)
    return;

  g.setGradientFill(juce::ColourGradient::vertical(
      juce::Colour(0xff101b25), chart.getY(), juce::Colour(0xff0a1118),
      chart.getBottom()));
  g.fillRoundedRectangle(chart, 14.0f);
  g.setColour(theme::borderSoft);
  g.drawRoundedRectangle(chart.reduced(0.5f), 14.0f, 1.0f);

  auto plot = chart;
  plot.removeFromLeft(46.0f);
  plot.removeFromRight(20.0f);
  plot.removeFromTop(16.0f);
  plot.removeFromBottom(28.0f);
  if (plot.getWidth() < 100.0f || plot.getHeight() < 70.0f)
    return;

  const auto trace =
      plot.withTrimmedLeft(4.0f).withTrimmedRight(8.0f);
  auto midiToY = [&](float midi) {
    return juce::jmap(midi, kMinMidi, kMaxMidi, plot.getBottom(),
                      plot.getY());
  };

  // Faint semitone grid.
  for (int midi = static_cast<int>(kMinMidi);
       midi <= static_cast<int>(kMaxMidi); midi += 2) {
    const float y = midiToY(static_cast<float>(midi));
    g.setColour(theme::borderSoft.withAlpha(0.55f));
    g.drawLine(trace.getX(), y, trace.getRight(), y, 0.8f);
  }

  // Open-string reference lines.
  constexpr int openStrings[] = {40, 45, 50, 55, 59, 64};
  g.setFont(theme::uiFont(9.0f, true));
  for (const int midi : openStrings) {
    const float y = midiToY(static_cast<float>(midi));
    g.setColour(theme::border.withAlpha(0.85f));
    g.drawLine(trace.getX(), y, trace.getRight(), y, 1.0f);
    g.setColour(theme::textDim);
    g.drawText(midiNoteName(static_cast<float>(midi)),
               juce::Rectangle<float>(chart.getX() + 10.0f, y - 8.0f, 30.0f,
                                      16.0f),
               juce::Justification::centredRight, false);
  }

  // Vertical time grid.
  constexpr int divisions = 4;
  const char *timeLabels[divisions + 1] = {"-8s", "-6s", "-4s", "-2s", "now"};
  g.setFont(theme::uiFont(8.5f, true));
  for (int i = 0; i <= divisions; ++i) {
    const float x = juce::jmap(static_cast<float>(i), 0.0f,
                               static_cast<float>(divisions), trace.getX(),
                               trace.getRight());
    g.setColour(theme::borderSoft.withAlpha(i == divisions ? 0.85f : 0.55f));
    g.drawLine(x, plot.getY(), x, plot.getBottom(), 0.8f);

    juce::Rectangle<float> labelRect(x - 24.0f, plot.getBottom() + 6.0f, 48.0f,
                                     14.0f);
    juce::Justification justification = juce::Justification::centred;
    if (i == 0) {
      labelRect.setX(x);
      justification = juce::Justification::centredLeft;
    } else if (i == divisions) {
      labelRect.setRight(x);
      justification = juce::Justification::centredRight;
    }
    g.setColour(theme::textDim);
    g.drawText(timeLabels[i], labelRect, justification, false);
  }

  juce::Path linePath;
  juce::Path fillPath;
  bool penDown = false;
  bool hasAnyData = false;
  bool hasLastPoint = false;
  float lastX = 0.0f;
  float lastY = 0.0f;

  auto finishSegment = [&] {
    if (!penDown)
      return;
    fillPath.lineTo(lastX, plot.getBottom());
    fillPath.closeSubPath();
    penDown = false;
  };

  for (size_t i = 0; i < kMaxPitchValues; ++i) {
    const size_t readIndex = (writeIndex_ + i) % kMaxPitchValues;
    const float frequency = pitchValues_[readIndex];
    if (!(frequency > 0.0f) || !std::isfinite(frequency)) {
      finishSegment();
      continue;
    }

    hasAnyData = true;
    const float x = juce::jmap(static_cast<float>(i), 0.0f,
                               static_cast<float>(kMaxPitchValues - 1),
                               trace.getX(), trace.getRight());
    const float y = midiToY(frequencyToMidi(frequency));
    if (!penDown) {
      linePath.startNewSubPath(x, y);
      fillPath.startNewSubPath(x, plot.getBottom());
      fillPath.lineTo(x, y);
      penDown = true;
    } else {
      linePath.lineTo(x, y);
      fillPath.lineTo(x, y);
    }
    lastX = x;
    lastY = y;
    hasLastPoint = true;
  }
  finishSegment();

  g.saveState();
  g.reduceClipRegion(plot.toNearestInt());
  if (hasAnyData) {
    g.setGradientFill(juce::ColourGradient::vertical(
        theme::teal.withAlpha(0.24f), plot.getY(),
        theme::teal.withAlpha(0.0f), plot.getBottom()));
    g.fillPath(fillPath);

    const juce::PathStrokeType roundedStroke(
        2.0f, juce::PathStrokeType::curved, juce::PathStrokeType::rounded);
    g.setColour(theme::teal.withAlpha(0.06f));
    g.strokePath(linePath, juce::PathStrokeType(
                               10.0f, juce::PathStrokeType::curved,
                               juce::PathStrokeType::rounded));
    g.setColour(theme::teal.withAlpha(0.12f));
    g.strokePath(linePath, juce::PathStrokeType(
                               6.0f, juce::PathStrokeType::curved,
                               juce::PathStrokeType::rounded));

    juce::Path strokedLine;
    roundedStroke.createStrokedPath(strokedLine, linePath);
    g.setGradientFill(juce::ColourGradient(
        theme::amber.withAlpha(0.95f), trace.getX(), plot.getCentreY(),
        theme::teal, trace.getRight(), plot.getCentreY(), false));
    g.fillPath(strokedLine);

    if (hasLastPoint) {
      g.setColour(theme::amberBright.withAlpha(0.14f));
      g.fillEllipse(lastX - 11.0f, lastY - 11.0f, 22.0f, 22.0f);
      g.setColour(theme::amberBright.withAlpha(0.28f));
      g.fillEllipse(lastX - 6.5f, lastY - 6.5f, 13.0f, 13.0f);
      g.setColour(theme::amberBright);
      g.fillEllipse(lastX - 3.5f, lastY - 3.5f, 7.0f, 7.0f);
      g.setColour(theme::text.withAlpha(0.9f));
      g.fillEllipse(lastX - 1.6f, lastY - 1.6f, 3.2f, 3.2f);
    }
  } else {
    g.setColour(theme::textMuted);
    g.setFont(theme::uiFont(12.5f, true));
    g.drawText("WAITING FOR PITCH",
               plot.withTrimmedTop(plot.getHeight() * 0.38f),
               juce::Justification::centred, false);
    g.setColour(theme::textDim);
    g.setFont(theme::uiFont(9.5f));
    g.drawText("Play a note to trace bends and vibrato",
               plot.withTrimmedTop(plot.getHeight() * 0.52f),
               juce::Justification::centred, false);
  }
  g.restoreState();
}

void FrequencyPlot::timerCallback() {
  float latestPitch = pitchState_.getPitch();
  pitchValues_[writeIndex_] = latestPitch;
  writeIndex_ = (writeIndex_ + 1) % kMaxPitchValues;
  repaint();
}

BendVibratoView::BendVibratoView(PitchState &pitchState)
    : frequencyPlot_(pitchState) {
  addAndMakeVisible(frequencyPlot_);
}

void BendVibratoView::resized() {
  frequencyPlot_.setBounds(getLocalBounds());
}
} // namespace fretmaxer
