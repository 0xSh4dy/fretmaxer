#include "UI/Layout/HeaderComponent.h"

#include "Log.h"
#include "UI/Theme.h"

namespace fretmaxer {
namespace {
void drawPickGlyph(juce::Graphics &g, juce::Rectangle<float> icon,
                   juce::Colour colour) {
  const float cx = icon.getCentreX();
  const float cy = icon.getCentreY();
  const float w = icon.getWidth() * 0.50f;
  const float h = icon.getHeight() * 0.58f;

  juce::Path pick;
  pick.startNewSubPath(cx, cy + h * 0.46f);
  pick.cubicTo(cx - w * 0.56f, cy + h * 0.18f, cx - w * 0.64f, cy - h * 0.40f,
               cx - w * 0.28f, cy - h * 0.46f);
  pick.cubicTo(cx - w * 0.02f, cy - h * 0.52f, cx + w * 0.34f, cy - h * 0.50f,
               cx + w * 0.43f, cy - h * 0.27f);
  pick.cubicTo(cx + w * 0.55f, cy + h * 0.05f, cx + w * 0.24f, cy + h * 0.30f,
               cx, cy + h * 0.46f);
  pick.closeSubPath();

  g.setColour(colour);
  g.fillPath(pick);
}
} // namespace

HeaderComponent::HeaderComponent() {
  homeButton_.setToggleState(true,
                             juce::NotificationType::dontSendNotification);
  configureButton(homeButton_, ViewMode::Home);
  configureButton(tunerButton_, ViewMode::Tuner);
  configureButton(plotButton_, ViewMode::BendVibrato);
}

void HeaderComponent::configureButton(juce::Button &b, ViewMode mode) {
  b.onClick = [this, mode] {
    if (currentMode_ != mode) {
      LOG("changing the mode to " << static_cast<int>(mode));
      currentMode_ = mode;
      onButtonClicked_(mode);
    }
  };
  b.setClickingTogglesState(true);
  b.setRadioGroupId(1001, juce::NotificationType::dontSendNotification);
  b.setColour(juce::TextButton::buttonColourId, juce::Colour(0xff17232f));
  b.setColour(juce::TextButton::buttonOnColourId, theme::amber);
  b.setColour(juce::TextButton::textColourOffId, juce::Colour(0xffaebbc9));
  b.setColour(juce::TextButton::textColourOnId, juce::Colour(0xff1a1206));
  b.setMouseCursor(juce::MouseCursor::PointingHandCursor);
  addAndMakeVisible(b);
}

void HeaderComponent::paint(juce::Graphics &g) {
  auto bounds = getLocalBounds().toFloat();

  g.setGradientFill(juce::ColourGradient::vertical(
      juce::Colour(0xff101821), bounds.getY(), juce::Colour(0xff0b1118),
      bounds.getBottom()));
  g.fillRect(bounds);

  // Warm accent hairline running along part of the bottom edge
  g.setGradientFill(juce::ColourGradient(
      theme::amber.withAlpha(0.55f), bounds.getX(), bounds.getBottom() - 0.5f,
      theme::amber.withAlpha(0.0f), bounds.getX() + bounds.getWidth() * 0.35f,
      bounds.getBottom() - 0.5f, false));
  g.drawLine(bounds.getX(), bounds.getBottom() - 0.5f,
             bounds.getX() + bounds.getWidth() * 0.35f,
             bounds.getBottom() - 0.5f, 1.0f);
  g.setColour(theme::borderSoft);
  g.drawLine(bounds.getX(), bounds.getBottom() - 0.5f, bounds.getRight(),
             bounds.getBottom() - 0.5f, 1.0f);

  // Brand mark and wordmark
  if (!brandBounds_.isEmpty()) {
    g.saveState();
    g.reduceClipRegion(brandBounds_);
    auto brand = brandBounds_.toFloat();
    const float iconSize =
        juce::jlimit(32.0f, 42.0f, brand.getHeight() * 0.55f);
    auto icon = juce::Rectangle<float>(
        brand.getX(), brand.getCentreY() - iconSize * 0.5f, iconSize, iconSize);
    g.setGradientFill(juce::ColourGradient(
        theme::amberBright, icon.getX(), icon.getY(), theme::amberDeep,
        icon.getRight(), icon.getBottom(), false));
    g.fillRoundedRectangle(icon, iconSize * 0.28f);
    g.setColour(juce::Colours::white.withAlpha(0.25f));
    g.drawRoundedRectangle(icon.reduced(0.5f), iconSize * 0.28f, 1.0f);
    drawPickGlyph(g, icon, juce::Colour(0xff1b1309).withAlpha(0.92f));

    auto textArea = brand.withTrimmedLeft(iconSize + 12.0f)
                        .reduced(0.0f, brand.getHeight() * 0.16f);
    auto titleArea = textArea.removeFromTop(textArea.getHeight() * 0.64f);
    g.setColour(theme::text);
    g.setFont(theme::uiFont(
        juce::jlimit(16.0f, 21.0f, brand.getHeight() * 0.275f), true));
    g.drawText("FRETMAXER", titleArea, juce::Justification::bottomLeft, false);

    g.setColour(theme::amber.withAlpha(0.88f));
    g.setFont(theme::uiFont(9.0f, true));
    g.drawText("GUITAR WORKBENCH", textArea, juce::Justification::centredLeft,
               false);
    g.restoreState();
  }

  // Navigation track
  if (!navTrackBounds_.isEmpty()) {
    auto track = navTrackBounds_.toFloat();
    g.setColour(juce::Colour(0xff070c11));
    g.fillRoundedRectangle(track, track.getHeight() * 0.5f);
    g.setColour(theme::borderSoft);
    g.drawRoundedRectangle(track.reduced(0.5f), track.getHeight() * 0.5f, 1.0f);
  }

  // Calibration chip
  if (!statusChipBounds_.isEmpty()) {
    auto chip = statusChipBounds_.toFloat();
    g.setColour(theme::surface);
    g.fillRoundedRectangle(chip, chip.getHeight() * 0.5f);
    g.setColour(theme::border);
    g.drawRoundedRectangle(chip.reduced(0.5f), chip.getHeight() * 0.5f, 1.0f);

    auto dot = juce::Rectangle<float>(chip.getX() + 13.0f,
                                      chip.getCentreY() - 3.0f, 6.0f, 6.0f);
    g.setColour(theme::amber.withAlpha(0.22f));
    g.fillEllipse(dot.expanded(4.0f));
    g.setColour(theme::amber);
    g.fillEllipse(dot);

    g.setColour(theme::text);
    g.setFont(theme::uiFont(11.0f, true));
    g.drawText("A4 440 Hz", chip.withTrimmedLeft(26.0f).withTrimmedRight(10.0f),
               juce::Justification::centredLeft, false);
  }
}

void HeaderComponent::resized() {
  auto bounds = getLocalBounds();
  const int sidePad = bounds.getWidth() < 900 ? 18 : 32;
  auto area = bounds.reduced(sidePad, 0);
  const bool compact = bounds.getWidth() < 1020;

  if (compact) {
    statusChipBounds_ = {};
  } else {
    statusChipBounds_ =
        area.removeFromRight(140).withSizeKeepingCentre(132, 34);
  }

  const int brandWidth = compact ? juce::jmin(220, area.getWidth() / 2) : 300;
  brandBounds_ = area.removeFromLeft(brandWidth);

  const int desiredTrackWidth = compact ? 300 : 372;
  const int trackWidth =
      juce::jmin(desiredTrackWidth, juce::jmax(180, area.getWidth() - 12));
  const int trackHeight = juce::jmin(48, juce::jmax(34, getHeight() - 24));
  navTrackBounds_ = area.withSizeKeepingCentre(trackWidth, trackHeight);

  auto inner = navTrackBounds_.reduced(4);
  const int gap = 3;
  const int buttonWidth = (inner.getWidth() - gap * 2) / 3;
  const int totalWidth = buttonWidth * 3 + gap * 2;
  inner = inner.withSizeKeepingCentre(totalWidth, inner.getHeight());

  homeButton_.setBounds(inner.removeFromLeft(buttonWidth));
  inner.removeFromLeft(gap);
  plotButton_.setBounds(inner.removeFromLeft(buttonWidth));
  inner.removeFromLeft(gap);
  tunerButton_.setBounds(inner.removeFromLeft(buttonWidth));
}
} // namespace fretmaxer
