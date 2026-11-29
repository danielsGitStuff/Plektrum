// Add / edit track: instrument category, type and variant, name, colour,
// strings and tuning, capo, frets and sound. Used for new tracks and for
// "Track Properties…".
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

Kirigami.Dialog {
    id: dlg

    required property var score
    property int trackIndex: -1          // -1 = new track
    property int category: 0             // 0 stringed, 1 orchestra, 2 drums
    property int typeIndex: 0
    property int variantIndex: 0
    property string trackName: ""
    property color trackColor: "#e04040"
    property var tuning: [64, 59, 55, 50, 45, 40]
    property int capo: 0
    property int frets: 24
    property int program: 25
    property bool twelve: false
    // What the track had when the dialog opened (to detect lost notes).
    property int origStrings: 6
    property bool origPercussion: false

    readonly property bool percussion: category === 2

    title: trackIndex < 0 ? i18nc("@title:window", "Add Track") : i18nc("@title:window", "Track Properties")
    preferredWidth: Kirigami.Units.gridUnit * 34
    padding: Kirigami.Units.largeSpacing
    standardButtons: Kirigami.Dialog.Ok | Kirigami.Dialog.Cancel

    readonly property var gm: score.gmNames()
    readonly property var drumKits: [[0, "Standard Kit"], [8, "Room Kit"], [16, "Power Kit"], [24, "Electronic Kit"],
                                     [25, "TR-808 Kit"], [32, "Jazz Kit"], [40, "Brush Kit"], [48, "Orchestra Kit"]]

    readonly property var g6: [64, 59, 55, 50, 45, 40]
    readonly property var b4: [43, 38, 33, 28]
    // Category → types → variants [label, program, tuning, twelve-string]
    readonly property var catalog: [
        [[i18n("Acoustic Guitar"), [[i18n("Steel"), 25, g6], [i18n("12-String"), 25, g6, true], [i18n("Nylon"), 24, g6]]],
         [i18n("Electric Guitar"), [[i18n("Clean"), 27, g6], [i18n("Jazz"), 26, g6], [i18n("Muted"), 28, g6], [i18n("Overdrive"), 29, g6],
                                     [i18n("Distortion"), 30, g6], [i18n("Harmonics"), 31, g6], [i18n("7-String"), 30, [64, 59, 55, 50, 45, 40, 35]]]],
         [i18n("Bass"), [[i18n("Fingered"), 33, b4], [i18n("Picked"), 34, b4], [i18n("Fretless"), 35, b4], [i18n("Slap"), 36, b4],
                          [i18n("5-String"), 33, [43, 38, 33, 28, 23]], [i18n("Acoustic"), 32, b4]]],
         [i18n("Other"), [[i18n("Banjo"), 105, [62, 59, 55, 50, 67]], [i18n("Ukulele"), 24, [69, 64, 60, 67]],
                           [i18n("Mandolin"), 25, [76, 69, 62, 55]], [i18n("Sitar"), 104, g6]]]],
        [[i18n("Keyboards"), 0], [i18n("Chromatic Percussion"), 8], [i18n("Organ"), 16], [i18n("Strings"), 40], [i18n("Ensemble"), 48],
         [i18n("Brass"), 56], [i18n("Reed"), 64], [i18n("Pipe"), 72], [i18n("Synth Lead"), 80], [i18n("Synth Pad"), 88],
         [i18n("Synth Effects"), 96], [i18n("Ethnic"), 104], [i18n("Percussive"), 112], [i18n("Sound Effects"), 120]],
        [[i18n("Drum Kit"), 0]]
    ]
    readonly property var presets: ({
        3: [[i18n("Standard (top three)"), [64, 59, 55]]],
        4: [[i18n("Bass standard"), b4], [i18n("Bass drop D"), [43, 38, 33, 26]], [i18n("Ukulele"), [69, 64, 60, 67]], [i18n("Mandolin"), [76, 69, 62, 55]]],
        5: [[i18n("Bass standard"), [43, 38, 33, 28, 23]], [i18n("Banjo open G"), [62, 59, 55, 50, 67]]],
        6: [[i18n("Standard"), g6], [i18n("Drop D"), [64, 59, 55, 50, 45, 38]], [i18n("Half step down"), [63, 58, 54, 49, 44, 39]],
            [i18n("Full step down"), [62, 57, 53, 48, 43, 38]], [i18n("Drop C"), [62, 57, 53, 48, 43, 36]], [i18n("DADGAD"), [62, 57, 55, 50, 45, 38]],
            [i18n("Open G"), [62, 59, 55, 50, 43, 38]], [i18n("Open D"), [62, 57, 54, 50, 45, 38]], [i18n("Open E"), [64, 59, 56, 52, 47, 40]]],
        7: [[i18n("Standard"), [64, 59, 55, 50, 45, 40, 35]], [i18n("Drop A"), [64, 59, 55, 50, 45, 40, 33]]]
    })

    function noteName(n) {
        return ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][((n % 12) + 12) % 12] + (Math.floor(n / 12) - 1)
    }
    function types() {
        return category === 0 ? catalog[0].map(t => t[0]) : catalog[category].map(t => t[0])
    }
    function variants() {
        if (category === 0) return (catalog[0][typeIndex] || catalog[0][0])[1].map(v => v[0])
        if (category === 1) { const base = catalog[1][typeIndex][1]; return gm.slice(base, base + 8) }
        return drumKits.map(k => k[1])
    }
    function pickVariant(v) {
        variantIndex = v
        if (category === 0) {
            const t = catalog[0][typeIndex], x = t[1][v]
            program = x[1]; tuning = x[2].slice(); twelve = !!x[3]
            trackName = x[0] + " " + t[0].split(" ").pop()
            if (t[0] === i18n("Bass") || t[0] === i18n("Other")) trackName = t[0] === i18n("Bass") ? x[0] + " " + i18n("Bass") : x[0]
        } else if (category === 1) {
            program = catalog[1][typeIndex][1] + v
            twelve = false
            if (tuning.length === 0) tuning = g6.slice()
            trackName = gm[program]
        } else {
            program = drumKits[v][0]
            twelve = false
            tuning = [0, 0, 0, 0, 0, 0]
            trackName = i18n("Drums")
        }
    }
    function setCategory(c) {
        category = c
        typeIndex = 0
        if (c !== 2 && tuning.every(n => n === 0)) tuning = g6.slice()
        pickVariant(0)
    }

    function openNew() {
        trackIndex = -1
        origStrings = 6; origPercussion = false
        capo = 0; frets = 24; trackColor = "#e04040"
        tuning = g6.slice()
        category = 0; typeIndex = 0
        pickVariant(0)
        open()
    }
    function openEdit(i) {
        const p = JSON.parse(score.trackProperties(i))
        trackIndex = i
        origStrings = p.tuning.length; origPercussion = p.percussion
        trackName = p.name; trackColor = p.color; tuning = p.tuning; capo = p.capo; frets = p.frets
        program = p.program; twelve = p.twelve
        // Select the list entries that match the track, as well as possible.
        if (p.percussion) {
            category = 2; typeIndex = 0
            variantIndex = Math.max(0, drumKits.findIndex(k => k[0] === p.program))
        } else {
            let found = false
            for (let t = 0; t < catalog[0].length && !found; t++) {
                const v = catalog[0][t][1].findIndex(x => x[1] === p.program && x[2].length === p.tuning.length)
                if (v >= 0) { category = 0; typeIndex = t; variantIndex = v; found = true }
            }
            if (!found) {
                category = 1
                typeIndex = Math.max(0, catalog[1].findIndex(f => p.program >= f[1] && p.program < f[1] + 8))
                variantIndex = p.program - catalog[1][typeIndex][1]
            }
        }
        open()
    }

    function apply() {
        score.applyTrack(trackIndex, trackName, percussion, tuning.join(","), capo, frets, program, trackColor.toString(), twelve)
        close()
    }
    onAccepted: {
        const incompatible = trackIndex >= 0 && (tuning.length !== origStrings || percussion !== origPercussion)
        if (incompatible && score.trackHasNotes(trackIndex)) {
            open()  // keep the dialog visible behind the question
            lossDialog.open()
        } else {
            apply()
        }
    }

    Kirigami.PromptDialog {
        id: lossDialog
        title: i18nc("@title:dialog", "Remove All Notes?")
        subtitle: i18n("“%1” already contains notes. They cannot be kept when the number of strings changes or when switching between drums and a pitched instrument.\n\nApply the change and remove all notes of this track?", dlg.trackName)
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: [
            Kirigami.Action {
                text: i18nc("@action:button", "Remove Notes and Apply")
                icon.name: "edit-delete"
                onTriggered: { lossDialog.close(); dlg.apply() }
            }
        ]
    }

    ColorDialog {
        id: colorDialog
        selectedColor: dlg.trackColor
        onAccepted: dlg.trackColor = selectedColor
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        QQC2.TabBar {
            Layout.fillWidth: true
            currentIndex: dlg.category
            QQC2.TabButton { text: i18nc("@title:tab", "Stringed"); onClicked: dlg.setCategory(0) }
            QQC2.TabButton { text: i18nc("@title:tab", "Orchestra"); onClicked: dlg.setCategory(1) }
            QQC2.TabButton { text: i18nc("@title:tab", "Drums"); onClicked: dlg.setCategory(2) }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: Kirigami.Units.gridUnit * 8
            // Equal halves: types | variants
            QQC2.ScrollView {
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                Layout.fillHeight: true
                ListView {
                    model: dlg.types()
                    currentIndex: dlg.typeIndex
                    clip: true
                    delegate: QQC2.ItemDelegate {
                        required property int index
                        required property string modelData
                        width: ListView.view.width
                        text: modelData
                        highlighted: ListView.isCurrentItem
                        onClicked: { dlg.typeIndex = index; dlg.pickVariant(0) }
                    }
                }
            }
            QQC2.ScrollView {
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                Layout.fillHeight: true
                ListView {
                    model: dlg.variants()
                    currentIndex: dlg.variantIndex
                    clip: true
                    delegate: QQC2.ItemDelegate {
                        required property int index
                        required property string modelData
                        width: ListView.view.width
                        text: modelData
                        highlighted: ListView.isCurrentItem
                        onClicked: dlg.pickVariant(index)
                    }
                }
            }
        }

        Kirigami.FormLayout {
            Layout.fillWidth: true

            RowLayout {
                Kirigami.FormData.label: i18nc("@label:textbox", "Name:")
                QQC2.Button {
                    implicitWidth: Kirigami.Units.gridUnit * 1.6
                    onClicked: colorDialog.open()
                    contentItem: Rectangle { color: dlg.trackColor; radius: 2 }
                    QQC2.ToolTip.text: i18n("Track colour")
                    QQC2.ToolTip.visible: hovered
                }
                QQC2.TextField {
                    Layout.fillWidth: true
                    text: dlg.trackName
                    maximumLength: 40
                    onTextEdited: dlg.trackName = text
                }
            }

            QQC2.SpinBox {
                Kirigami.FormData.label: i18nc("@label:spinbox", "Strings:")
                visible: !dlg.percussion
                from: 3; to: 7
                value: dlg.tuning.length
                onValueModified: {
                    const p = dlg.presets[value]
                    dlg.tuning = p ? p[0][1].slice() : dlg.tuning.slice(0, value)
                }
            }

            QQC2.ComboBox {
                id: presetBox
                Kirigami.FormData.label: i18nc("@label:listbox", "Tuning:")
                visible: !dlg.percussion
                Layout.fillWidth: true
                readonly property var list: dlg.presets[dlg.tuning.length] || []
                model: list.map(p => p[0]).concat([i18nc("tuning", "Custom")])
                currentIndex: {
                    const i = list.findIndex(p => p[1].join() === dlg.tuning.join())
                    return i < 0 ? list.length : i
                }
                onActivated: (i) => { if (i < list.length) dlg.tuning = list[i][1].slice() }
            }

            RowLayout {
                Kirigami.FormData.label: i18nc("@label", "Strings, high to low:")
                visible: !dlg.percussion
                Repeater {
                    model: dlg.percussion ? 0 : dlg.tuning.length
                    QQC2.SpinBox {
                        required property int index
                        from: 0; to: 127
                        value: dlg.tuning[index]
                        implicitWidth: Kirigami.Units.gridUnit * 4
                        textFromValue: (v) => dlg.noteName(v)
                        valueFromText: (t) => value
                        onValueModified: { const t = dlg.tuning.slice(); t[index] = value; dlg.tuning = t }
                    }
                }
            }

            RowLayout {
                Kirigami.FormData.label: i18nc("@label:spinbox", "Capo:")
                visible: !dlg.percussion
                QQC2.SpinBox { from: 0; to: 24; value: dlg.capo; onValueModified: dlg.capo = value }
                QQC2.Label { text: i18nc("@label:spinbox", "Frets:"); Layout.leftMargin: Kirigami.Units.largeSpacing }
                QQC2.SpinBox { from: 12; to: 36; value: dlg.frets; onValueModified: dlg.frets = value }
            }

            RowLayout {
                Kirigami.FormData.label: i18nc("@label:listbox", "Sound:")
                QQC2.ComboBox {
                    Layout.fillWidth: true
                    model: dlg.percussion ? dlg.drumKits.map(k => k[1]) : dlg.gm.map((n, i) => (i + 1) + ". " + n)
                    currentIndex: dlg.percussion ? Math.max(0, dlg.drumKits.findIndex(k => k[0] === dlg.program)) : dlg.program
                    onActivated: (i) => dlg.program = dlg.percussion ? dlg.drumKits[i][0] : i
                }
                QQC2.ToolButton {
                    icon.name: "media-playback-start"
                    onClicked: dlg.score.previewSound(dlg.program, dlg.percussion, dlg.tuning.join(","))
                    QQC2.ToolTip.text: i18n("Listen")
                    QQC2.ToolTip.visible: hovered
                }
            }
        }
    }
}
