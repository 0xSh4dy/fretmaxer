#include "juce_core/juce_core.h"
#include "juce_events/juce_events.h"
#include "juce_gui_basics/juce_gui_basics.h"

#include "MainComponent.h"

class Fretmaxer : public juce::JUCEApplication {
public:
  Fretmaxer() = default;

  const juce::String getApplicationName() override { return "Fretmaxer"; }

  const juce::String getApplicationVersion() override { return "1.0.0"; }

  void initialise(const juce::String &commandLine) override {
    juce::ignoreUnused(commandLine);
    mainWindow_.reset(new MainWindow(getApplicationName()));
  }

  void shutdown() override { mainWindow_ = nullptr; }

  class MainWindow : public juce::DocumentWindow {
  public:
    explicit MainWindow(juce::String name)
        : DocumentWindow(
              name,
              juce::Desktop::getInstance().getDefaultLookAndFeel().findColour(
                  juce::ResizableWindow::backgroundColourId),
              DocumentWindow::allButtons) {
      setUsingNativeTitleBar(true);
      setContentOwned(new fretmaxer::MainComponent(), true);
      setResizable(true, true);
      centreWithSize(getWidth(), getHeight());
      setVisible(true);
    }

    void closeButtonPressed() override {
      juce::JUCEApplication::getInstance()->systemRequestedQuit();
    }

  private:
    JUCE_DECLARE_NON_COPYABLE_WITH_LEAK_DETECTOR(MainWindow)
  };

private:
  std::unique_ptr<MainWindow> mainWindow_;
};

START_JUCE_APPLICATION(Fretmaxer)