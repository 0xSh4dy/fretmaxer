#include "UI/Layout/FooterComponent.h"

#include "UI/Theme.h"

namespace fretmaxer {
FooterComponent::FooterComponent() {
  addAndMakeVisible(label_);
  label_.setText("Fretmaxer, your guitar assistant..",
                 juce::NotificationType::dontSendNotification);
  label_.setJustificationType(juce::Justification::centred);
  label_.setFont(theme::uiFont(13.5f));
  label_.setColour(juce::Label::textColourId, juce::Colour(0xff94a2b2));
}

void FooterComponent::resized() {
  label_.setBounds(getLocalBounds().reduced(100, 0));
}

void FooterComponent::paint(juce::Graphics &g) {
  auto bounds = getLocalBounds().toFloat();
  g.setGradientFill(juce::ColourGradient::vertical(
      juce::Colour(0xff0e151d), bounds.getY(), juce::Colour(0xff090e14),
      bounds.getBottom()));
  g.fillRect(bounds);

  g.setColour(theme::borderSoft);
  g.drawLine(0.0f, 0.5f, bounds.getWidth(), 0.5f, 1.0f);

  // Small decorative markers on either side of the tagline
  const float cy = bounds.getCentreY();
  g.setColour(theme::amber.withAlpha(0.85f));
  g.fillEllipse(32.0f, cy - 2.0f, 4.0f, 4.0f);
  g.setColour(theme::amber.withAlpha(0.30f));
  g.fillEllipse(41.0f, cy - 2.0f, 4.0f, 4.0f);
  g.setColour(theme::amber.withAlpha(0.12f));
  g.fillEllipse(50.0f, cy - 2.0f, 4.0f, 4.0f);

  g.setColour(theme::textDim);
  g.setFont(theme::uiFont(10.5f, true));
  g.drawText("v1.0", bounds.reduced(32.0f, 0.0f),
             juce::Justification::centredRight, false);
}
} // namespace fretmaxer
