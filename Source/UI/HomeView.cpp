#include "HomeView.h"
#include "Theme.h"

#include <cmath>

namespace fretmaxer {
namespace {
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
  g.setGradientFill(juce::ColourGradient::vertical(
      top, bounds.getY(), bottom, bounds.getBottom()));
  g.fillRoundedRectangle(bounds, corner);
  g.setColour(borderColour);
  g.drawRoundedRectangle(bounds.reduced(0.5f), corner, 1.0f);
}


void drawExpressionCurve(juce::Graphics &g, juce::Rectangle<float> board) {
  const float x0 = board.getX() + board.getWidth() * 0.04f;
  const float x1 = board.getRight() - board.getWidth() * 0.05f;
  const float baseline = board.getCentreY() + board.getHeight() * 0.13f;
  const float bendHeight = board.getHeight() * 0.42f;
  const float vibratoAmp = board.getHeight() * 0.085f;

  auto smoothStep = [](float edge0, float edge1, float x) {
    const float t =
        juce::jlimit(0.0f, 1.0f, (x - edge0) / (edge1 - edge0));
    return t * t * (3.0f - 2.0f * t);
  };

  juce::Path curve;
  constexpr int steps = 96;
  for (int i = 0; i <= steps; ++i) {
    const float t = static_cast<float>(i) / static_cast<float>(steps);
    const float bendEnv = smoothStep(0.14f, 0.38f, t) *
                          (1.0f - 0.10f * smoothStep(0.82f, 0.97f, t));
    const float vibEnv =
        smoothStep(0.42f, 0.52f, t) * (1.0f - smoothStep(0.86f, 0.97f, t));
    const float vib = std::sin((t - 0.42f) *
                               juce::MathConstants<float>::twoPi * 5.0f) *
                      vibEnv;
    const float x = juce::jmap(t, 0.0f, 1.0f, x0, x1);
    const float y = baseline - bendEnv * bendHeight - vib * vibratoAmp;

    if (i == 0)
      curve.startNewSubPath(x, y);
    else
      curve.lineTo(x, y);
  }

  g.setColour(theme::amber.withAlpha(0.10f));
  g.strokePath(curve, juce::PathStrokeType(10.0f, juce::PathStrokeType::curved,
                                           juce::PathStrokeType::rounded));
  g.setColour(theme::amber.withAlpha(0.22f));
  g.strokePath(curve, juce::PathStrokeType(4.5f, juce::PathStrokeType::curved,
                                           juce::PathStrokeType::rounded));
  g.setColour(theme::amberBright);
  g.strokePath(curve, juce::PathStrokeType(2.2f, juce::PathStrokeType::curved,
                                           juce::PathStrokeType::rounded));

  const auto end = curve.getCurrentPosition();
  g.setColour(theme::amber.withAlpha(0.24f));
  g.fillEllipse(end.x - 7.0f, end.y - 7.0f, 14.0f, 14.0f);
  g.setColour(theme::amberBright);
  g.fillEllipse(end.x - 3.0f, end.y - 3.0f, 6.0f, 6.0f);
}

void drawFretboardVisual(juce::Graphics &g, juce::Rectangle<float> area) {
  if (area.getWidth() < 120.0f || area.getHeight() < 110.0f)
    return;

  drawSoftShadow(g, area, 18.0f);
  drawPanel(g, area, 18.0f, juce::Colour(0xff0c141c),
            juce::Colour(0xff0c1219), juce::Colour(0xff233343));

  g.saveState();
  juce::Path clip;
  clip.addRoundedRectangle(area.reduced(1.0f), 17.0f);
  g.reduceClipRegion(clip);

  // Warm studio glow behind the instrument.
  g.setGradientFill(juce::ColourGradient(
      theme::amber.withAlpha(0.10f), area.getCentreX(),
      area.getCentreY() + area.getHeight() * 0.08f,
      theme::amber.withAlpha(0.0f),
      area.getCentreX() + area.getWidth() * 0.55f, area.getCentreY(), true));
  g.fillRect(area);

  auto inner = area.reduced(17.0f, 14.0f);

  // Panel header
  auto headerRow = inner.removeFromTop(16.0f);
  g.setColour(theme::amber);
  g.fillEllipse(headerRow.getX(), headerRow.getCentreY() - 2.5f, 5.0f, 5.0f);
  g.setFont(theme::uiFont(9.5f, true));
  g.setColour(theme::textMuted);
  g.drawText("PITCH TRACE", headerRow.withTrimmedLeft(11.0f),
             juce::Justification::centredLeft, false);
  g.setColour(theme::textDim);
  g.drawText("BEND  /  VIBRATO", headerRow,
             juce::Justification::centredRight, false);

  inner.removeFromTop(6.0f);

  // Small tuning notes strip along the bottom.
  auto noteRow = inner.removeFromBottom(16.0f);
  const char *notes[] = {"E", "A", "D", "G", "B", "e"};
  g.setFont(theme::uiFont(9.0f, true));
  for (int i = 0; i < 6; ++i) {
    const float x =
        noteRow.getX() + noteRow.getWidth() * (static_cast<float>(i) + 0.5f) / 6.0f;
    g.setColour(i == 0 ? theme::amber : theme::textDim);
    g.drawText(notes[i], juce::Rectangle<float>(x - 10.0f, noteRow.getY(),
                                                20.0f, noteRow.getHeight()),
               juce::Justification::centred, false);
  }

  auto boardArea = inner.reduced(0.0f, 10.0f);

  // Faint analyser grid behind the fretboard
  for (int i = 1; i < 5; ++i) {
    const float y = boardArea.getY() +
                    boardArea.getHeight() * static_cast<float>(i) / 5.0f;
    g.setColour(juce::Colours::white.withAlpha(0.025f));
    g.drawHorizontalLine(juce::roundToInt(y), boardArea.getX(),
                         boardArea.getRight());
  }

  const float boardHeight =
      juce::jlimit(58.0f, 214.0f, boardArea.getHeight() * 0.62f);
  auto board = juce::Rectangle<float>(
      boardArea.getX(), boardArea.getCentreY() - boardHeight * 0.5f,
      boardArea.getWidth(), boardHeight);

  // Rosewood fretboard
  g.setGradientFill(juce::ColourGradient(
      juce::Colour(0xff3a251a), board.getX(), board.getY(),
      juce::Colour(0xff21130d), board.getRight(), board.getBottom(), false));
  g.fillRoundedRectangle(board, 12.0f);

  // Subtle wood grain
  for (int i = 1; i <= 5; ++i) {
    const float y = board.getY() + board.getHeight() * static_cast<float>(i) / 6.0f;
    g.setColour(juce::Colour(0xfff7cfa3).withAlpha(0.055f));
    g.drawHorizontalLine(juce::roundToInt(y), board.getX() + 6.0f,
                         board.getRight() - 6.0f);
  }
  g.setColour(juce::Colour(0xaaf2c493).withAlpha(0.30f));
  g.drawRoundedRectangle(board.reduced(0.5f), 12.0f, 1.0f);

  // Fret wires
  const float frets[] = {0.11f, 0.21f, 0.30f, 0.385f, 0.462f,
                         0.532f, 0.598f, 0.658f, 0.714f, 0.766f,
                         0.814f, 0.858f, 0.900f, 0.940f, 0.977f};
  for (const float fret : frets) {
    const float x = board.getX() + board.getWidth() * fret;
    g.setColour(juce::Colours::black.withAlpha(0.42f));
    g.drawLine(x + 1.2f, board.getY() + 2.0f, x + 1.2f,
               board.getBottom() - 2.0f, 1.8f);
    g.setColour(juce::Colour(0xffb8c2cc).withAlpha(0.78f));
    g.drawLine(x, board.getY() + 2.0f, x, board.getBottom() - 2.0f, 1.25f);
    g.setColour(juce::Colours::white.withAlpha(0.24f));
    g.drawLine(x - 0.45f, board.getY() + 2.5f, x - 0.45f,
               board.getBottom() - 2.5f, 0.5f);
  }

  // Pearl inlays
  const float dotRadius = juce::jlimit(2.5f, 4.6f, board.getHeight() * 0.048f);
  const float singleDots[] = {0.255f, 0.422f, 0.565f, 0.840f, 0.920f};
  for (const float pos : singleDots) {
    const float x = board.getX() + board.getWidth() * pos;
    g.setColour(juce::Colour(0xffead9c1).withAlpha(0.72f));
    g.fillEllipse(x - dotRadius, board.getCentreY() - dotRadius,
                  dotRadius * 2.0f, dotRadius * 2.0f);
  }
  {
    const float x = board.getX() + board.getWidth() * 0.685f;
    const float offset = board.getHeight() * 0.17f;
    g.setColour(juce::Colour(0xffead9c1).withAlpha(0.72f));
    g.fillEllipse(x - dotRadius, board.getCentreY() - offset - dotRadius,
                  dotRadius * 2.0f, dotRadius * 2.0f);
    g.fillEllipse(x - dotRadius, board.getCentreY() + offset - dotRadius,
                  dotRadius * 2.0f, dotRadius * 2.0f);
  }

  // Nut
  g.setColour(juce::Colour(0xffe6d8c2).withAlpha(0.88f));
  g.fillRoundedRectangle(board.getX() - 1.5f, board.getY() + 1.5f, 4.0f,
                         board.getHeight() - 3.0f, 1.8f);

  // Six strings, from high e (top) to low E (bottom)
  const float stringPad = board.getHeight() * 0.18f;
  const float stringSpan = board.getHeight() - stringPad * 2.0f;
  for (int i = 0; i < 6; ++i) {
    const float y = board.getY() + stringPad +
                    stringSpan * static_cast<float>(i) / 5.0f;
    const float thickness = 0.8f + static_cast<float>(i) * 0.36f;
    const juce::Colour stringColour =
        i >= 3 ? juce::Colour(0xffc9a064) : juce::Colour(0xffdfe5ea);

    const float left = board.getX() - 2.0f;
    const float right = board.getRight() + 2.0f;

    g.setColour(juce::Colours::black.withAlpha(0.42f));
    g.drawLine(left, y + 1.4f, right, y + 1.4f, thickness + 1.0f);
    g.setColour(stringColour);
    g.drawLine(left, y, right, y, thickness);
    g.setColour(juce::Colours::white.withAlpha(0.30f));
    g.drawLine(left, y - thickness * 0.25f, right, y - thickness * 0.25f,
               thickness * 0.35f);
  }

  drawExpressionCurve(g, board);
  g.restoreState();
}

void drawCardIcon(juce::Graphics &g, juce::Rectangle<float> tile, int kind,
                  juce::Colour accent) {
  g.setColour(accent.withAlpha(0.12f));
  g.fillRoundedRectangle(tile, 12.0f);
  g.setColour(accent.withAlpha(0.32f));
  g.drawRoundedRectangle(tile.reduced(0.5f), 12.0f, 1.0f);

  auto icon = tile.reduced(10.0f);
  const float cx = icon.getCentreX();
  const float cy = icon.getCentreY();
  const float size = juce::jmin(icon.getWidth(), icon.getHeight());

  if (kind == 0) {
    // Tuner dial
    const float r = size * 0.40f;
    juce::Path arc;
    arc.addCentredArc(cx, cy + r * 0.28f, r, r, 0.0f,
                      juce::MathConstants<float>::pi * 1.18f,
                      juce::MathConstants<float>::pi * 1.82f, true);
    g.setColour(accent);
    g.strokePath(arc, juce::PathStrokeType(2.2f,
                                           juce::PathStrokeType::curved,
                                           juce::PathStrokeType::rounded));

    juce::Path needle;
    needle.startNewSubPath(cx, cy + r * 0.18f);
    needle.lineTo(cx + r * 0.44f, cy - r * 0.42f);
    g.strokePath(needle, juce::PathStrokeType(2.0f,
                                              juce::PathStrokeType::curved,
                                              juce::PathStrokeType::rounded));
    g.fillEllipse(cx - 2.5f, cy + r * 0.18f - 2.5f, 5.0f, 5.0f);
  } else if (kind == 1) {
    // Bend and vibrato waveform
    juce::Path wave;
    const float left = icon.getX();
    const float width = icon.getWidth();
    wave.startNewSubPath(left, cy + size * 0.16f);
    wave.cubicTo(left + width * 0.16f, cy + size * 0.16f,
                 left + width * 0.22f, cy - size * 0.34f,
                 left + width * 0.44f, cy - size * 0.34f);
    wave.cubicTo(left + width * 0.56f, cy - size * 0.34f,
                 left + width * 0.58f, cy - size * 0.08f,
                 left + width * 0.66f, cy - size * 0.08f);
    wave.cubicTo(left + width * 0.73f, cy - size * 0.08f,
                 left + width * 0.72f, cy - size * 0.30f,
                 left + width * 0.80f, cy - size * 0.30f);
    wave.cubicTo(left + width * 0.88f, cy - size * 0.30f,
                 left + width * 0.88f, cy + size * 0.04f,
                 left + width, cy + size * 0.04f);
    g.setColour(accent);
    g.strokePath(wave, juce::PathStrokeType(2.2f,
                                            juce::PathStrokeType::curved,
                                            juce::PathStrokeType::rounded));
    g.setColour(accent.withAlpha(0.28f));
    g.fillEllipse(left + width - 3.5f, cy + size * 0.04f - 3.5f, 7.0f, 7.0f);
  } else {
    // Mini chord / fret diagram
    const float left = icon.getX() + size * 0.12f;
    const float right = icon.getRight() - size * 0.12f;
    const float top = icon.getY() + size * 0.10f;
    const float bottom = icon.getBottom() - size * 0.10f;
    g.setColour(accent.withAlpha(0.55f));
    for (int i = 0; i < 4; ++i) {
      const float x = juce::jmap(static_cast<float>(i), 0.0f, 3.0f, left, right);
      g.drawLine(x, top, x, bottom, 1.4f);
    }
    for (int i = 0; i < 3; ++i) {
      const float y = juce::jmap(static_cast<float>(i), 0.0f, 2.0f, top, bottom);
      g.drawLine(left, y, right, y, 1.4f);
    }
    const float col1 = juce::jmap(1.0f, 0.0f, 3.0f, left, right);
    const float col2 = juce::jmap(2.0f, 0.0f, 3.0f, left, right);
    const float rowMid = juce::jmap(1.0f, 0.0f, 2.0f, top, bottom);
    const float rowBot = juce::jmap(2.0f, 0.0f, 2.0f, top, bottom);
    g.setColour(accent);
    g.fillEllipse(col1 - 2.8f, rowMid - 2.8f, 5.6f, 5.6f);
    g.fillEllipse(col2 - 2.8f, rowBot - 2.8f, 5.6f, 5.6f);
    g.fillEllipse(col1 - 2.8f, rowBot - 2.8f, 5.6f, 5.6f);
  }
}

void drawHeroCopy(juce::Graphics &g, juce::Rectangle<float> area) {
  if (area.getWidth() < 120.0f || area.getHeight() < 90.0f)
    return;

  // Headline, fit to the available width.
  const juce::String line1("Everything between you");
  const juce::String line2("and the perfect note.");
  float headlineSize = juce::jlimit(20.0f, 34.0f, area.getWidth() * 0.055f);
  auto headlineFont = theme::uiFont(headlineSize, true);
  const float maxLineWidth =
      juce::jmax(juce::GlyphArrangement::getStringWidth(headlineFont, line1),
                 juce::GlyphArrangement::getStringWidth(headlineFont, line2));
  if (maxLineWidth > area.getWidth() && maxLineWidth > 0.0f)
    headlineSize *= area.getWidth() / maxLineWidth;
  headlineSize = juce::jmax(18.0f, headlineSize);
  headlineFont = theme::uiFont(headlineSize, true);
  const float lineHeight = headlineSize * 1.17f;

  const juce::String subtitle =
      "A refined workspace for tuning, expressive bends, vibrato analysis "
      "and everyday practice.";
  const auto subtitleFont =
      theme::uiFont(juce::jlimit(11.5f, 14.0f, area.getHeight() * 0.042f));
  juce::AttributedString subtitleText;
  subtitleText.append(subtitle, subtitleFont, theme::textMuted);
  subtitleText.setJustification(juce::Justification::topLeft);
  juce::TextLayout subtitleLayout;
  subtitleLayout.createLayout(subtitleText, area.getWidth());
  const float subtitleHeight = subtitleLayout.getHeight();

  const float eyebrowHeight = 16.0f;
  const float chipsHeight = 28.0f;
  const float gapAfterEyebrow = 11.0f;
  const float gapAfterHeadline = 12.0f;
  const float gapBeforeChips = 22.0f;
  const float blockHeight = eyebrowHeight + gapAfterEyebrow +
                            lineHeight * 2.0f + gapAfterHeadline +
                            subtitleHeight + gapBeforeChips + chipsHeight;

  // Vertically centre the whole copy block inside the hero card.
  auto content = area;
  if (content.getHeight() > blockHeight)
    content.removeFromTop((content.getHeight() - blockHeight) * 0.5f);

  // Eyebrow label
  auto eyebrow = content.removeFromTop(eyebrowHeight);
  g.setColour(theme::amber);
  g.fillRoundedRectangle(eyebrow.getX(), eyebrow.getCentreY() - 1.0f, 18.0f,
                         2.0f, 1.0f);
  g.setFont(theme::uiFont(10.0f, true));
  g.setColour(theme::amber);
  g.drawText("GUITAR ASSISTANT SUITE", eyebrow.withTrimmedLeft(28.0f),
             juce::Justification::centredLeft, false);
  content.removeFromTop(gapAfterEyebrow);

  auto headlineArea = content.removeFromTop(lineHeight * 2.0f);
  g.setColour(theme::text);
  g.setFont(headlineFont);
  g.drawText(line1,
             headlineArea.removeFromTop(headlineArea.getHeight() * 0.5f),
             juce::Justification::centredLeft, false);
  g.drawText(line2, headlineArea, juce::Justification::centredLeft, false);
  content.removeFromTop(gapAfterHeadline);

  auto subtitleArea = content.removeFromTop(subtitleHeight);
  subtitleLayout.draw(g, subtitleArea);
  content.removeFromTop(gapBeforeChips);

  // Feature chips
  auto chipsArea = content.removeFromTop(chipsHeight);
  const char *chips[] = {"TUNE", "BEND", "VIBRATO", "PRACTICE"};
  const auto chipFont = theme::uiFont(9.5f, true);
  float x = chipsArea.getX();
  for (int i = 0; i < 4; ++i) {
    const float textWidth =
        juce::GlyphArrangement::getStringWidth(chipFont, chips[i]);
    const float chipWidth = textWidth + 24.0f;
    if (x + chipWidth > chipsArea.getRight())
      break;
    juce::Rectangle<float> chip(x, chipsArea.getY(), chipWidth, 28.0f);
    if (i == 0) {
      g.setColour(theme::amber.withAlpha(0.14f));
      g.fillRoundedRectangle(chip, 14.0f);
      g.setColour(theme::amber.withAlpha(0.42f));
      g.drawRoundedRectangle(chip.reduced(0.5f), 14.0f, 1.0f);
      g.setColour(theme::amberBright);
    } else {
      g.setColour(theme::surfaceHigh);
      g.fillRoundedRectangle(chip, 14.0f);
      g.setColour(theme::border);
      g.drawRoundedRectangle(chip.reduced(0.5f), 14.0f, 1.0f);
      g.setColour(juce::Colour(0xffbcc8d5));
    }
    g.setFont(chipFont);
    g.drawText(chips[i], chip, juce::Justification::centred, false);
    x = chip.getRight() + 8.0f;
  }
}

void drawCardPreview(juce::Graphics &g, juce::Rectangle<float> area, int kind,
                     juce::Colour accent) {
  if (area.getWidth() < 40.0f || area.getHeight() < 14.0f)
    return;

  if (kind == 0) {
    // Pitch meter
    const float trackHeight = 6.0f;
    auto track = juce::Rectangle<float>(
        area.getX(), area.getCentreY() - trackHeight * 0.5f, area.getWidth(),
        trackHeight);
    g.setColour(theme::surfaceLow);
    g.fillRoundedRectangle(track, trackHeight * 0.5f);
    g.setColour(theme::borderSoft);
    g.drawRoundedRectangle(track.reduced(0.5f), trackHeight * 0.5f, 1.0f);

    g.setColour(theme::border);
    for (int i = 1; i < 4; ++i) {
      const float x = track.getX() + track.getWidth() * static_cast<float>(i) / 4.0f;
      g.drawLine(x, track.getY() - 2.0f, x, track.getBottom() + 2.0f, 1.0f);
    }

    const float centreX = track.getCentreX();
    g.setColour(accent.withAlpha(0.55f));
    g.fillRoundedRectangle(centreX - 1.0f, track.getY() - 5.0f, 2.0f,
                           trackHeight + 10.0f, 1.0f);

    const float dotX = centreX + track.getWidth() * 0.13f;
    g.setColour(accent.withAlpha(0.22f));
    g.fillEllipse(dotX - 8.0f, track.getCentreY() - 8.0f, 16.0f, 16.0f);
    g.setColour(accent);
    g.fillEllipse(dotX - 4.0f, track.getCentreY() - 4.0f, 8.0f, 8.0f);
  } else if (kind == 1) {
    // Expression curve sparkline
    juce::Path wave;
    constexpr int points = 64;
    for (int i = 0; i <= points; ++i) {
      const float t = static_cast<float>(i) / static_cast<float>(points);
      const float x = juce::jmap(t, 0.0f, 1.0f, area.getX(), area.getRight());
      const float bend = juce::jlimit(0.0f, 1.0f, (t - 0.12f) / 0.28f);
      const float vib = (t > 0.42f ? 1.0f : 0.0f) *
                        std::sin((t - 0.42f) *
                                 juce::MathConstants<float>::twoPi * 3.5f);
      const float y = area.getCentreY() + area.getHeight() * 0.18f -
                      bend * area.getHeight() * 0.34f -
                      vib * area.getHeight() * 0.15f;
      if (i == 0)
        wave.startNewSubPath(x, y);
      else
        wave.lineTo(x, y);
    }
    g.setColour(accent.withAlpha(0.10f));
    g.strokePath(wave, juce::PathStrokeType(7.0f, juce::PathStrokeType::curved,
                                            juce::PathStrokeType::rounded));
    g.setColour(accent.withAlpha(0.85f));
    g.strokePath(wave, juce::PathStrokeType(1.8f, juce::PathStrokeType::curved,
                                            juce::PathStrokeType::rounded));
  } else {
    // Rhythm / practice bars
    const int barCount = 28;
    const float gap = 3.5f;
    const float barWidth =
        (area.getWidth() - gap * static_cast<float>(barCount - 1)) /
        static_cast<float>(barCount);
    for (int i = 0; i < barCount; ++i) {
      const float pattern =
          0.26f + 0.74f * (0.5f + 0.5f * std::sin(static_cast<float>(i) * 0.72f +
                                                 0.6f));
      const float h = juce::jmax(4.0f, area.getHeight() * pattern);
      const float x = area.getX() + static_cast<float>(i) * (barWidth + gap);
      const float y = area.getBottom() - h;
      g.setColour(accent.withAlpha(i % 4 == 0 ? 0.85f : 0.30f));
      g.fillRoundedRectangle(x, y, barWidth, h,
                             juce::jmin(2.5f, barWidth * 0.5f));
    }
  }
}

void drawFeatureCard(juce::Graphics &g, juce::Rectangle<float> card,
                     const char *title, const char *description,
                     const char *index, juce::Colour accent, int iconKind) {
  drawSoftShadow(g, card, 16.0f);
  drawPanel(g, card, 16.0f, juce::Colour(0xff151f29),
            juce::Colour(0xff101821), theme::borderSoft);

  const float padX = juce::jlimit(14.0f, 20.0f, card.getWidth() * 0.045f);
  auto inner = card.reduced(padX,
                            juce::jlimit(14.0f, 18.0f, card.getHeight() * 0.09f));

  const float iconSize = juce::jlimit(34.0f, 44.0f, card.getHeight() * 0.24f);
  auto topRow = inner.removeFromTop(iconSize);
  auto iconTile = topRow.removeFromLeft(iconSize);
  drawCardIcon(g, iconTile, iconKind, accent);

  g.setFont(theme::uiFont(10.5f, true));
  g.setColour(theme::textDim.withAlpha(0.72f));
  g.drawText(index, topRow, juce::Justification::topRight, false);

  inner.removeFromTop(10.0f);

  auto titleArea = inner.removeFromTop(20.0f);
  g.setColour(theme::text);
  g.setFont(theme::uiFont(juce::jlimit(13.5f, 15.5f, card.getWidth() * 0.038f),
                          true));
  g.drawText(title, titleArea, juce::Justification::centredLeft, false);
  inner.removeFromTop(4.0f);

  const auto descFont =
      theme::uiFont(juce::jlimit(10.5f, 11.5f, card.getWidth() * 0.030f));
  juce::AttributedString descText;
  descText.append(description, descFont, theme::textMuted);
  descText.setJustification(juce::Justification::topLeft);
  juce::TextLayout descLayout;
  descLayout.createLayout(descText, inner.getWidth());
  const float descHeight = juce::jmin(descLayout.getHeight(), 36.0f);
  descLayout.draw(g, inner.removeFromTop(descHeight));

  inner.removeFromTop(10.0f);
  if (inner.getHeight() > 20.0f) {
    const float previewHeight = juce::jmin(34.0f, inner.getHeight());
    auto previewArea = inner.withSizeKeepingCentre(inner.getWidth(), previewHeight);
    drawCardPreview(g, previewArea, iconKind, accent);
  }

  auto bottomAccent = card.reduced(padX, 0.0f);
  bottomAccent = bottomAccent.removeFromBottom(16.0f)
                     .removeFromLeft(28.0f)
                     .withSizeKeepingCentre(24.0f, 3.0f);
  g.setColour(accent.withAlpha(0.85f));
  g.fillRoundedRectangle(bottomAccent, 1.5f);
}
} // namespace

void HomeView::paint(juce::Graphics &g) {
  auto bounds = getLocalBounds().toFloat();
  if (bounds.isEmpty())
    return;

  // Base studio backdrop
  g.setGradientFill(juce::ColourGradient::vertical(
      juce::Colour(0xff0d141c), bounds.getY(), juce::Colour(0xff090e14),
      bounds.getBottom()));
  g.fillRect(bounds);

  // Ambient warm and cool light pools
  g.setGradientFill(juce::ColourGradient(
      theme::amberDeep.withAlpha(0.055f), bounds.getX() + bounds.getWidth() * 0.12f,
      bounds.getBottom(), theme::amberDeep.withAlpha(0.0f),
      bounds.getX() + bounds.getWidth() * 0.12f + bounds.getHeight() * 0.75f,
      bounds.getBottom(), true));
  g.fillRect(bounds);
  g.setGradientFill(juce::ColourGradient(
      theme::teal.withAlpha(0.045f), bounds.getRight() - bounds.getWidth() * 0.10f,
      bounds.getY(), theme::teal.withAlpha(0.0f),
      bounds.getRight() - bounds.getWidth() * 0.10f + bounds.getHeight() * 0.65f,
      bounds.getY(), true));
  g.fillRect(bounds);

  const float padX = juce::jlimit(20.0f, 44.0f, bounds.getWidth() * 0.032f);
  const float padY = juce::jlimit(16.0f, 30.0f, bounds.getHeight() * 0.048f);
  auto content = bounds.reduced(padX, padY);
  if (content.getWidth() < 180.0f || content.getHeight() < 160.0f)
    return;

  const float gap = juce::jlimit(10.0f, 20.0f, content.getHeight() * 0.028f);
  const float cardsHeight =
      juce::jlimit(140.0f, 200.0f, content.getHeight() * 0.25f);
  auto cardsRow = content.removeFromBottom(cardsHeight);
  content.removeFromBottom(gap);
  auto hero = content;

  // Hero card
  drawSoftShadow(g, hero, 22.0f);
  drawPanel(g, hero, 22.0f, juce::Colour(0xff17222d),
            juce::Colour(0xff101821), juce::Colour(0xff283848));

  // Faint top edge highlight
  g.setGradientFill(juce::ColourGradient(
      juce::Colours::white.withAlpha(0.14f), hero.getX() + 24.0f, hero.getY(),
      juce::Colours::white.withAlpha(0.0f), hero.getRight() - 24.0f,
      hero.getY(), false));
  g.drawLine(hero.getX() + 24.0f, hero.getY() + 1.0f,
             hero.getRight() - 24.0f, hero.getY() + 1.0f, 1.0f);

  const float heroPadX = juce::jlimit(20.0f, 34.0f, hero.getWidth() * 0.028f);
  const float heroPadY = juce::jlimit(18.0f, 30.0f, hero.getHeight() * 0.07f);
  auto heroInner = hero.reduced(heroPadX, heroPadY);
  auto visualArea =
      heroInner.removeFromRight(heroInner.getWidth() * 0.46f);
  heroInner.removeFromRight(juce::jlimit(16.0f, 30.0f, hero.getWidth() * 0.025f));
  drawHeroCopy(g, heroInner);
  drawFretboardVisual(g, visualArea);

  // Feature cards
  const struct {
    const char *title;
    const char *description;
    const char *index;
    juce::Colour accent;
    int iconKind;
  } cards[] = {
      {"Precision Tuner",
       "Chromatic tuning with clear pitch feedback for every string.",
       "01", theme::amber, 0},
      {"Bend & Vibrato Lab",
       "Visualise bends, vibrato depth and expressive pitch in real time.",
       "02", theme::teal, 1},
      {"Practice Studio",
       "Warm-ups, chord shapes and scales in one focused space.", "03",
       theme::rose, 2},
  };

  const float cardGap = gap;
  const float cardWidth =
      (cardsRow.getWidth() - cardGap * 2.0f) / 3.0f;
  for (int i = 0; i < 3; ++i) {
    auto card = cardsRow.removeFromLeft(cardWidth);
    drawFeatureCard(g, card, cards[i].title, cards[i].description,
                    cards[i].index, cards[i].accent, cards[i].iconKind);
    if (i < 2)
      cardsRow.removeFromLeft(cardGap);
  }
}
} // namespace fretmaxer
