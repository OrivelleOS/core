import QtQuick 2.15
import calamares.slideshow 1.0

Presentation {
    id: presentation
    function nextSlide() { presentation.goToNextSlide() }
    Timer {
        interval: 7000
        running: presentation.activatedInCalamares
        repeat: true
        onTriggered: presentation.nextSlide()
    }
    Slide {
        Rectangle { anchors.fill: parent; color: "#101a35" }
        Text { anchors.centerIn: parent; text: "OrivelleOS"; color: "#f4f8ff"; font.pixelSize: 42; font.bold: true }
    }
    Slide {
        Rectangle { anchors.fill: parent; color: "#18233f" }
        Text { anchors.centerIn: parent; text: "Liquid glass, thoughtfully tuned"; color: "#ffffff"; font.pixelSize: 26; font.bold: true }
    }
    Slide {
        Rectangle { anchors.fill: parent; color: "#0c1224" }
        Text { anchors.centerIn: parent; text: "Your system is being prepared"; color: "#f4f8ff"; font.pixelSize: 28; font.bold: true }
    }
}
