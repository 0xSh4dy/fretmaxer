#include "juce_core/juce_core.h"
#include "juce_events/juce_events.h"
#include "juce_gui_basics/juce_gui_basics.h"

#include "Log.h"
#include "MainComponent.h"
#include "UI/Theme.h"

class Fretmaxer : public juce::JUCEApplication {
public:
  Fretmaxer() = default;

  const juce::String getApplicationName() override { return "Fretmaxer"; }

  const juce::String getApplicationVersion() override { return "1.0.0"; }

  void initialise(const juce::String &commandLine) override {
    juce::ignoreUnused(commandLine);

    fileLogger_.reset(juce::FileLogger::createDefaultAppLogger(
        "Fretmaxer", "fretmaxer.log", "Fretmaxer debug log"));
    juce::Logger::setCurrentLogger(fileLogger_.get());

    if (fileLogger_ != nullptr)
      LOG("Log file: " << fileLogger_->getLogFile().getFullPathName());

    mainWindow_.reset(new MainWindow(getApplicationName()));
  }

  void shutdown() override {
    mainWindow_ = nullptr;
    juce::Logger::setCurrentLogger(nullptr);
    fileLogger_.reset();
  }

  class MainWindow : public juce::DocumentWindow {
  public:
    explicit MainWindow(juce::String name)
        : DocumentWindow(
              name,
              fretmaxer::theme::ink, DocumentWindow::allButtons) {
      setUsingNativeTitleBar(true);
      setContentOwned(new fretmaxer::MainComponent(), true);
      setResizable(true, true);
      setResizeLimits(920, 620, 4096, 2304);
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
  std::unique_ptr<juce::FileLogger> fileLogger_;
  std::unique_ptr<MainWindow> mainWindow_;
};

START_JUCE_APPLICATION(Fretmaxer)