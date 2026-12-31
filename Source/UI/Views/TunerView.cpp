#include "UI/Theme.h"
#include "UI/Views/TunerView.h"

#include <array>
#include <cmath>
#include <utility>

namespace fretmaxer {
namespace {

struct TuningPreset {
  const char *name;
  const char *notes;
};

constexpr std::array<TuningPreset, 6> kTunings{{
    {"Standard", "E  A  D  G  B  E"},
    {"Drop D", "D  A  D  G  B  E"},
    {"Half Step Down", "Eb  Ab  Db  Gb  Bb  Eb"},
    {"Full Step Down", "D  G  C  F  A  D"},
    {"DADGAD", "D  A  D  G  A  D"},
    {"Open G", "D  G  D  G  B  D"},
}};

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

void drawString(juce::Graphics &g, float x1, float y1, float x2, float y2,
                float thickness, juce::Colour colour, bool active) {
  if (active) {
    g.setColour(theme::amber.withAlpha(0.16f));
    g.drawLine(x1, y1, x2, y2, thickness + 6.0f);
    g.setColour(theme::amber.withAlpha(0.45f));
    g.drawLine(x1, y1, x2, y2, thickness + 2.5f);
  }

  g.setColour(juce::Colours::black.withAlpha(0.35f));
  g.drawLine(x1, y1 + 1.2f, x2, y2 + 1.2f, thickness + 0.8f);

  g.setColour(active ? theme::amberBright : colour);
  g.drawLine(x1, y1, x2, y2, thickness + (active ? 0.8f : 0.0f));

  if (!active) {
    g.setColour(juce::Colours::white.withAlpha(0.28f));
    g.drawLine(x1, y1 - thickness * 0.25f, x2, y2 - thickness * 0.25f,
               thickness * 0.35f);
  }
}

void drawStrings(juce::Graphics &g, juce::Rectangle<float> area,
                 int activeString) {
  if (area.getWidth() < 120.0f || area.getHeight() < 80.0f)
    return;

  const float x1 = area.getX() + area.getWidth() * 0.04f;
  const float x2 = area.getRight() - area.getWidth() * 0.04f;
  const float cy = area.getCentreY();
  const float spread = juce::jmin(area.getHeight() * 0.40f, 104.0f);

  for (int i = 0; i < 6; ++i) {
    const float norm = static_cast<float>(i) / 5.0f;
    const float y = cy + juce::jmap(norm, 0.0f, 1.0f, -spread, spread);
    const float thickness = 0.9f + static_cast<float>(i) * 0.36f;
    const juce::Colour colour =
        i >= 3 ? juce::Colour(0xffc9a064) : juce::Colour(0xffdfe5ea);

    drawString(g, x1, y, x2, y, thickness, colour, i == activeString);
  }
}

} // namespace

class TunerView::TuningSelector final : public juce::Component {
public:
  TuningSelector() {
    addAndMakeVisible(combo_);
    for (size_t i = 0; i < kTunings.size(); ++i)
      combo_.addItem(kTunings[i].name, static_cast<int>(i) + 1);
    combo_.setSelectedId(1, juce::NotificationType::dontSendNotification);
    combo_.onChange = [this] { repaint(); };
  }

  void paint(juce::Graphics &g) override {
    auto bounds = getLocalBounds().toFloat();
    drawSoftShadow(g, bounds, 18.0f);
    drawPanel(g, bounds, 18.0f, juce::Colour(0xff151f29),
              juce::Colour(0xff101821), theme::borderSoft);

    auto area = getLocalBounds().toFloat().reduced(22.0f, 12.0f);
    if (!comboBounds_.isEmpty()) {
      area.setRight(static_cast<float>(comboBounds_.getX()) - 16.0f);
    }
    if (area.getWidth() < 60.0f)
      return;

    const int selected = juce::jlimit(1, static_cast<int>(kTunings.size()),
                                      combo_.getSelectedId());
    const auto &preset = kTunings[static_cast<size_t>(selected - 1)];

    const float totalHeight = 40.0f;
    float y = area.getCentreY() - totalHeight * 0.5f;

    g.setColour(theme::amber);
    g.fillRoundedRectangle(area.getX(), y + 5.0f, 14.0f, 2.0f, 1.0f);
    g.setFont(theme::uiFont(9.5f, true));
    g.drawText("CURRENT TUNING",
               juce::Rectangle<float>(area.getX() + 20.0f, y, area.getWidth(),
                                      12.0f),
               juce::Justification::centredLeft, false);

    y += 16.0f;
    g.setColour(theme::text);
    g.setFont(theme::uiFont(20.0f, true));
    g.drawText(preset.notes,
               juce::Rectangle<float>(area.getX(), y, area.getWidth(), 24.0f),
               juce::Justification::centredLeft, false);
  }

  void resized() override {
    auto area = getLocalBounds().reduced(22, 12);
    const int comboWidth =
        juce::jlimit(200, 320, juce::roundToInt(area.getWidth() * 0.34f));
    const int comboHeight = juce::jmin(40, juce::jmax(30, area.getHeight()));
    comboBounds_ =
        area.removeFromRight(comboWidth).withSizeKeepingCentre(comboWidth,
                                                               comboHeight);
    combo_.setBounds(comboBounds_);
  }

private:
  juce::ComboBox combo_;
  juce::Rectangle<int> comboBounds_;
};

class TunerView::CurrentNoteView final : public juce::Component {
public:
  void setNote(juce::String note, juce::String octave, juce::String label,
               int activeString) {
    noteName_ = std::move(note);
    octave_ = std::move(octave);
    stringLabel_ = std::move(label);
    activeString_ = activeString;
    repaint();
  }

  void paint(juce::Graphics &g) override {
    auto bounds = getLocalBounds().toFloat();
    drawSoftShadow(g, bounds, 20.0f);
    drawPanel(g, bounds, 20.0f, juce::Colour(0xff151f29),
              juce::Colour(0xff101821), theme::borderSoft);

    const float padX = juce::jlimit(16.0f, 24.0f, bounds.getWidth() * 0.04f);
    const float padY = juce::jlimit(14.0f, 20.0f, bounds.getHeight() * 0.045f);
    auto area = bounds.reduced(padX, padY);

    auto header = area.removeFromTop(16.0f);
    g.setColour(theme::amber);
    g.fillEllipse(header.getX(), header.getCentreY() - 2.5f, 5.0f, 5.0f);
    g.setColour(theme::textMuted);
    g.setFont(theme::uiFont(9.5f, true));
    g.drawText("CURRENT NOTE", header.withTrimmedLeft(11.0f),
               juce::Justification::centredLeft, false);
    g.setColour(theme::textDim);
    g.drawText("ON YOUR GUITAR", header, juce::Justification::centredRight,
               false);

    area.removeFromTop(6.0f);
    auto noteRow = area.removeFromTop(
        juce::jlimit(60.0f, 92.0f, area.getHeight() * 0.30f));

    const float noteSize = juce::jlimit(46.0f, 76.0f, noteRow.getHeight() * 0.82f);
    auto noteFont = theme::uiFont(noteSize, true);
    const float noteWidth =
        juce::GlyphArrangement::getStringWidth(noteFont, noteName_);

    g.setColour(theme::text);
    g.setFont(noteFont);
    g.drawText(noteName_,
               juce::Rectangle<float>(noteRow.getX(), noteRow.getY(),
                                      noteWidth + 4.0f, noteRow.getHeight()),
               juce::Justification::centredLeft, false);

    auto octaveFont = theme::uiFont(noteSize * 0.42f, true);
    g.setColour(theme::amber);
    g.setFont(octaveFont);
    g.drawText(octave_,
               juce::Rectangle<float>(noteRow.getX() + noteWidth + 4.0f,
                                      noteRow.getY() + noteRow.getHeight() * 0.08f,
                                      48.0f, noteRow.getHeight() * 0.5f),
               juce::Justification::topLeft, false);

    const auto pillFont = theme::uiFont(10.0f, true);
    const float pillWidth =
        juce::GlyphArrangement::getStringWidth(pillFont, stringLabel_) + 22.0f;
    const float pillHeight = 26.0f;
    const juce::Rectangle<float> pill(
        noteRow.getRight() - pillWidth,
        noteRow.getCentreY() - pillHeight * 0.5f, pillWidth, pillHeight);
    if (pill.getX() > noteRow.getX() + noteWidth + 34.0f) {
      g.setColour(theme::surfaceHigh.withAlpha(0.85f));
      g.fillRoundedRectangle(pill, pillHeight * 0.5f);
      g.setColour(theme::border);
      g.drawRoundedRectangle(pill.reduced(0.5f), pillHeight * 0.5f, 1.0f);
      g.setColour(theme::amberBright);
      g.setFont(pillFont);
      g.drawText(stringLabel_, pill, juce::Justification::centred, false);
    }

    area.removeFromTop(2.0f);
    drawStrings(g, area.reduced(0.0f, 4.0f), activeString_);
  }

private:
  juce::String noteName_{"A"};
  juce::String octave_{"2"};
  juce::String stringLabel_{"5th string open"};
  int activeString_ = 4;
};

class TunerView::PitchMeterView final : public juce::Component {
public:
  void setPitch(float frequencyHz, float targetHz, juce::String noteLabel) {
    frequency_ = frequencyHz;
    targetFrequency_ = targetHz;
    noteLabel_ = std::move(noteLabel);
    repaint();
  }

  void paint(juce::Graphics &g) override {
    auto bounds = getLocalBounds().toFloat();
    drawSoftShadow(g, bounds, 20.0f);
    drawPanel(g, bounds, 20.0f, juce::Colour(0xff151f29),
              juce::Colour(0xff101821), theme::borderSoft);

    const float padX = juce::jlimit(15.0f, 22.0f, bounds.getWidth() * 0.055f);
    const float padY = juce::jlimit(14.0f, 20.0f, bounds.getHeight() * 0.045f);
    auto area = bounds.reduced(padX, padY);

    float cents = 0.0f;
    if (frequency_ > 0.0f && targetFrequency_ > 0.0f) {
      cents = 1200.0f *
              std::log2(frequency_ / targetFrequency_);
    }
    const float clampedCents = juce::jlimit(-50.0f, 50.0f, cents);
    const bool inTune = std::abs(cents) <= 5.0f;
    const juce::Colour meterColour =
        inTune ? theme::teal : theme::amberBright;

    auto header = area.removeFromTop(16.0f);
    g.setColour(theme::amber);
    g.fillEllipse(header.getX(), header.getCentreY() - 2.5f, 5.0f, 5.0f);
    g.setColour(theme::textMuted);
    g.setFont(theme::uiFont(9.5f, true));
    g.drawText("FREQUENCY", header.withTrimmedLeft(11.0f),
               juce::Justification::centredLeft, false);
    g.setColour(theme::amberBright);
    g.drawText(noteLabel_, header, juce::Justification::centredRight, false);

    area.removeFromTop(6.0f);
    auto readoutRow = area.removeFromTop(
        juce::jlimit(54.0f, 82.0f, area.getHeight() * 0.26f));

    const juce::String frequencyText(frequency_, 1);
    auto readoutFont = theme::uiFont(
        juce::jlimit(36.0f, 58.0f, readoutRow.getHeight() * 0.78f), true);
    const float frequencyWidth =
        juce::GlyphArrangement::getStringWidth(readoutFont, frequencyText);

    g.setColour(theme::text);
    g.setFont(readoutFont);
    g.drawText(frequencyText,
               juce::Rectangle<float>(readoutRow.getX(), readoutRow.getY(),
                                      frequencyWidth + 4.0f,
                                      readoutRow.getHeight()),
               juce::Justification::centredLeft, false);

    auto hzFont =
        theme::uiFont(juce::jlimit(14.0f, 20.0f, readoutRow.getHeight() * 0.28f),
                      true);
    g.setColour(theme::textMuted);
    g.setFont(hzFont);
    g.drawText("Hz",
               juce::Rectangle<float>(
                   readoutRow.getX() + frequencyWidth + 8.0f,
                   readoutRow.getY() + readoutRow.getHeight() * 0.36f, 40.0f,
                   readoutRow.getHeight() * 0.46f),
               juce::Justification::centredLeft, false);

    auto centsRow = area.removeFromTop(22.0f);
    const int roundedCents = juce::roundToInt(cents);
    juce::String centsText;
    if (roundedCents > 0)
      centsText = "+" + juce::String(roundedCents) + " cents";
    else
      centsText = juce::String(roundedCents) + " cents";
    g.setColour(inTune ? theme::teal : theme::amberBright);
    g.setFont(theme::uiFont(12.5f, true));
    g.drawText(centsText, centsRow, juce::Justification::centredLeft, false);

    g.setColour(theme::textDim);
    g.setFont(theme::uiFont(10.0f, true));
    g.drawText("TARGET " + juce::String(targetFrequency_, 1) + " Hz", centsRow,
               juce::Justification::centredRight, false);

    area.removeFromTop(4.0f);
    auto scaleRow = area.removeFromBottom(16.0f);
    g.setColour(theme::textDim);
    g.setFont(theme::uiFont(9.5f, true));
    g.drawText("-50", scaleRow, juce::Justification::left, false);
    g.drawText("0", scaleRow, juce::Justification::centred, false);
    g.drawText("+50", scaleRow, juce::Justification::right, false);

    auto gauge = area.reduced(2.0f, 0.0f);
    if (gauge.getHeight() < 40.0f || gauge.getWidth() < 80.0f)
      return;

    const float radius =
        juce::jmin(gauge.getWidth() * 0.46f,
                   juce::jmax(20.0f, gauge.getHeight() - 14.0f));
    const float cx = gauge.getCentreX();
    const float pivotY = gauge.getBottom() - 9.0f;
    const float halfPi = juce::MathConstants<float>::halfPi;

    auto arc = [&](float fromCents, float toCents) {
      const float fromAngle = fromCents / 50.0f * halfPi;
      const float toAngle = toCents / 50.0f * halfPi;
      juce::Path p;
      p.addCentredArc(cx, pivotY, radius, radius, 0.0f, fromAngle, toAngle,
                      true);
      return p;
    };

    g.setColour(theme::surfaceLow);
    g.strokePath(arc(-50.0f, 50.0f),
                 juce::PathStrokeType(10.0f, juce::PathStrokeType::curved,
                                      juce::PathStrokeType::rounded));
    g.setColour(theme::rose.withAlpha(0.55f));
    g.strokePath(arc(-50.0f, -6.0f),
                 juce::PathStrokeType(5.0f, juce::PathStrokeType::curved,
                                      juce::PathStrokeType::rounded));
    g.setColour(theme::teal.withAlpha(0.85f));
    g.strokePath(arc(-6.0f, 6.0f),
                 juce::PathStrokeType(5.0f, juce::PathStrokeType::curved,
                                      juce::PathStrokeType::rounded));
    g.setColour(theme::rose.withAlpha(0.55f));
    g.strokePath(arc(6.0f, 50.0f),
                 juce::PathStrokeType(5.0f, juce::PathStrokeType::curved,
                                      juce::PathStrokeType::rounded));

    for (int tick = -50; tick <= 50; tick += 5) {
      const bool major = tick % 25 == 0;
      const float angle = static_cast<float>(tick) / 50.0f * halfPi;
      const float dirX = std::sin(angle);
      const float dirY = -std::cos(angle);
      const float inner = radius - (major ? 24.0f : 16.0f);
      const float outer = radius - 9.0f;
      g.setColour(major ? theme::textMuted : theme::textDim.withAlpha(0.65f));
      g.drawLine(cx + dirX * inner, pivotY + dirY * inner,
                 cx + dirX * outer, pivotY + dirY * outer,
                 major ? 1.6f : 1.0f);
    }

    const float needleAngle = clampedCents / 50.0f * halfPi;
    const float nx = std::sin(needleAngle);
    const float ny = -std::cos(needleAngle);
    const float startRadius = 10.0f;
    const float tipRadius = radius - 14.0f;

    g.setColour(meterColour.withAlpha(0.20f));
    g.drawLine(cx + nx * startRadius, pivotY + ny * startRadius,
               cx + nx * tipRadius, pivotY + ny * tipRadius, 9.0f);
    g.setColour(meterColour);
    g.drawLine(cx + nx * startRadius, pivotY + ny * startRadius,
               cx + nx * tipRadius, pivotY + ny * tipRadius, 2.8f);

    g.setColour(meterColour.withAlpha(0.25f));
    g.fillEllipse(cx + nx * tipRadius - 7.0f, pivotY + ny * tipRadius - 7.0f,
                  14.0f, 14.0f);
    g.setColour(meterColour);
    g.fillEllipse(cx + nx * tipRadius - 3.5f, pivotY + ny * tipRadius - 3.5f,
                  7.0f, 7.0f);

    g.setColour(theme::surfaceHigh);
    g.fillEllipse(cx - 8.0f, pivotY - 8.0f, 16.0f, 16.0f);
    g.setColour(meterColour.withAlpha(0.80f));
    g.drawEllipse(cx - 8.0f, pivotY - 8.0f, 16.0f, 16.0f, 1.6f);
    g.fillEllipse(cx - 3.0f, pivotY - 3.0f, 6.0f, 6.0f);
  }

private:
  float frequency_{112.4f};
  float targetFrequency_{110.0f};
  juce::String noteLabel_{"A2"};
};

TunerView::TunerView() {
  tuningSelector_ = std::make_unique<TuningSelector>();
  currentNoteView_ = std::make_unique<CurrentNoteView>();
  pitchMeterView_ = std::make_unique<PitchMeterView>();

  addAndMakeVisible(*tuningSelector_);
  addAndMakeVisible(*currentNoteView_);
  addAndMakeVisible(*pitchMeterView_);

  // Dummy display values until real pitch detection is wired up.
  currentNoteView_->setNote("A", "2", "5th string open", 4);
  pitchMeterView_->setPitch(112.4f, 110.0f, "A2");
}

TunerView::~TunerView() = default;

void TunerView::paint(juce::Graphics &g) {
  auto bounds = getLocalBounds().toFloat();
  if (bounds.isEmpty())
    return;

  g.setGradientFill(juce::ColourGradient::vertical(
      juce::Colour(0xff0d141c), bounds.getY(), juce::Colour(0xff090e14),
      bounds.getBottom()));
  g.fillRect(bounds);

  g.setGradientFill(juce::ColourGradient(
      theme::amberDeep.withAlpha(0.055f),
      bounds.getX() + bounds.getWidth() * 0.12f, bounds.getBottom(),
      theme::amberDeep.withAlpha(0.0f),
      bounds.getX() + bounds.getWidth() * 0.12f + bounds.getHeight() * 0.75f,
      bounds.getBottom(), true));
  g.fillRect(bounds);

  g.setGradientFill(juce::ColourGradient(
      theme::teal.withAlpha(0.045f),
      bounds.getRight() - bounds.getWidth() * 0.10f, bounds.getY(),
      theme::teal.withAlpha(0.0f),
      bounds.getRight() - bounds.getWidth() * 0.10f + bounds.getHeight() * 0.65f,
      bounds.getY(), true));
  g.fillRect(bounds);
}

void TunerView::resized() {
  auto bounds = getLocalBounds();
  const int padX =
      juce::jlimit(20, 44, juce::roundToInt(bounds.getWidth() * 0.032f));
  const int padY =
      juce::jlimit(16, 30, juce::roundToInt(bounds.getHeight() * 0.048f));
  auto content = bounds.reduced(padX, padY);

  const int selectorHeight =
      juce::jlimit(72, 92, juce::roundToInt(content.getHeight() * 0.18f));
  tuningSelector_->setBounds(content.removeFromTop(selectorHeight));

  const int gap =
      juce::jlimit(10, 20, juce::roundToInt(content.getHeight() * 0.03f));
  content.removeFromTop(gap);

  if (content.getWidth() < 720) {
    const int noteHeight = juce::roundToInt(content.getHeight() * 0.55f);
    currentNoteView_->setBounds(content.removeFromTop(noteHeight));
    content.removeFromTop(gap);
    pitchMeterView_->setBounds(content);
  } else {
    const int leftWidth =
        juce::roundToInt((content.getWidth() - gap) * 0.57f);
    currentNoteView_->setBounds(content.removeFromLeft(leftWidth));
    content.removeFromLeft(gap);
    pitchMeterView_->setBounds(content);
  }
}
} // namespace fretmaxer
