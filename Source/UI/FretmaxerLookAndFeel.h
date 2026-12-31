#pragma once

#include "Theme.h"

#include "juce_gui_basics/juce_gui_basics.h"

namespace fretmaxer {
class FretmaxerLookAndFeel : public juce::LookAndFeel_V4 {
public:
  FretmaxerLookAndFeel() {
    setColour(juce::ResizableWindow::backgroundColourId, theme::ink);
    setColour(juce::Label::textColourId, theme::textMuted);
    setColour(juce::TooltipWindow::backgroundColourId, theme::surfaceHigh);
    setColour(juce::TooltipWindow::textColourId, theme::text);
    setColour(juce::ComboBox::backgroundColourId, theme::surfaceLow);
    setColour(juce::ComboBox::outlineColourId, theme::border);
    setColour(juce::ComboBox::textColourId, theme::text);
    setColour(juce::ComboBox::arrowColourId, theme::amber);
    setColour(juce::ComboBox::focusedOutlineColourId, theme::amber);
    setColour(juce::PopupMenu::backgroundColourId, theme::surface);
    setColour(juce::PopupMenu::textColourId, theme::text);
    setColour(juce::PopupMenu::highlightedBackgroundColourId,
              theme::amber.withAlpha(0.22f));
    setColour(juce::PopupMenu::highlightedTextColourId, theme::amberBright);
  }

  void drawButtonBackground(juce::Graphics &g, juce::Button &button,
                            const juce::Colour &backgroundColour,
                            bool isMouseOverButton,
                            bool isButtonDown) override {
    auto bounds = button.getLocalBounds().toFloat().reduced(0.5f);
    if (bounds.isEmpty())
      return;

    const float corner = bounds.getHeight() * 0.5f;
    const bool active = button.getToggleState();

    if (active) {
      // Soft warm glow around the active pill.
      g.setColour(theme::amber.withAlpha(0.18f));
      g.fillRoundedRectangle(bounds.expanded(2.0f, 1.0f), corner + 1.0f);

      g.setGradientFill(juce::ColourGradient(
          backgroundColour.brighter(0.16f), bounds.getX(), bounds.getY(),
          backgroundColour.darker(0.12f), bounds.getX(), bounds.getBottom(),
          false));
      g.fillRoundedRectangle(bounds, corner);

      // Glass highlight along the top edge.
      g.setColour(juce::Colours::white.withAlpha(0.24f));
      g.drawRoundedRectangle(bounds.reduced(0.75f), corner, 1.0f);
    } else if (isButtonDown || isMouseOverButton) {
      auto fill = backgroundColour;
      if (isButtonDown)
        fill = fill.brighter(0.16f);
      else if (isMouseOverButton)
        fill = fill.brighter(0.07f);

      g.setColour(fill);
      g.fillRoundedRectangle(bounds, corner);
      g.setColour(theme::amber.withAlpha(isMouseOverButton ? 0.30f : 0.45f));
      g.drawRoundedRectangle(bounds.reduced(0.5f), corner, 1.0f);
    }
  }

  void drawButtonText(juce::Graphics &g, juce::TextButton &button,
                      bool isMouseOverButton, bool isButtonDown) override {
    const bool active = button.getToggleState();

    auto colour = button.findColour(active ? juce::TextButton::textColourOnId
                                           : juce::TextButton::textColourOffId);
    if (!active && (isMouseOverButton || isButtonDown))
      colour = colour.brighter(0.35f);

    g.setColour(colour);
    g.setFont(theme::uiFont(11.5f, true));
    g.drawFittedText(button.getButtonText(),
                     button.getLocalBounds().reduced(6, 0),
                     juce::Justification::centred, 1);
  }
};
} // namespace fretmaxer
