import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.formcard as FormCard
import org.kde.plektrum
import org.kde.plektrum.about

Kirigami.ApplicationWindow {
    id: root
    width: 1280
    height: 820
    minimumWidth: 640
    title: score.loaded ? i18nc("@title:window", "%1%2 — Plektrum", score.title, score.modified ? " *" : "") : i18nc("@title:window", "Plektrum")

    function toPath(url) {
        let s = url.toString()
        return s.startsWith("file://") ? decodeURIComponent(s.substring(7)) : s
    }

    Kirigami.Action {
        id: newAction
        text: i18nc("@action", "New")
        icon.name: "document-new"
        shortcut: StandardKey.New
        onTriggered: root.guard(() => score.newSong())
    }
    Kirigami.Action {
        id: openAction
        text: i18nc("@action", "Open…")
        icon.name: "document-open"
        shortcut: StandardKey.Open
        onTriggered: root.guard(() => fileDialog.open())
    }
    Kirigami.Action {
        id: saveAction
        text: i18nc("@action", "Save")
        icon.name: "document-save"
        shortcut: StandardKey.Save
        enabled: score.loaded
        onTriggered: root.save()
    }
    Kirigami.Action {
        id: saveAsAction
        text: i18nc("@action", "Save As…")
        icon.name: "document-save-as"
        shortcut: StandardKey.SaveAs
        enabled: score.loaded
        onTriggered: saveDialog.open()
    }

    // Run `fn` now, or after asking about unsaved changes.
    property var pending: null
    property bool forceClose: false
    function guard(fn) {
        if (!score.modified) { fn(); return }
        pending = fn
        unsavedDialog.open()
    }
    function continuePending() {
        const fn = pending
        pending = null
        if (fn) fn()
    }
    onClosing: (close) => {
        if (score.modified && !forceClose) {
            close.accepted = false
            guard(() => { forceClose = true; root.close() })
        }
    }

    Kirigami.PromptDialog {
        id: unsavedDialog
        title: i18nc("@title:dialog", "Unsaved Changes")
        subtitle: i18n("“%1” has been modified. Do you want to save your changes?", score.title)
        standardButtons: Kirigami.Dialog.Save | Kirigami.Dialog.Discard | Kirigami.Dialog.Cancel
        onAccepted: {
            if (score.save()) root.continuePending()
            else saveDialog.open()
        }
        onDiscarded: { close(); root.continuePending() }
        onRejected: root.pending = null
    }

    function openRecent(path) {
        root.guard(() => score.open(path))
    }

    function save() {
        if (score.save()) showPassiveNotification(i18n("Saved"))
        else saveDialog.open()
    }

    FileDialog {
        id: saveDialog
        title: i18nc("@title:window", "Save as Guitar Pro 5")
        fileMode: FileDialog.SaveFile
        defaultSuffix: "gp5"
        nameFilters: [i18n("Guitar Pro 5 files (*.gp5)")]
        selectedFile: score.path !== "" ? "file://" + score.path.replace(/\.gp[34]$/i, ".gp5") : ""
        onAccepted: {
            if (score.saveAs(root.toPath(selectedFile))) {
                showPassiveNotification(i18n("Saved"))
                root.continuePending()
            }
        }
        onRejected: root.pending = null
    }


    readonly property var st: JSON.parse(score.editState || "{}")
    // Tab view colours: "auto" follows the system theme.
    property string tabTheme: score.configValue("TabTheme") || "auto"
    onTabThemeChanged: score.setConfigValue("TabTheme", tabTheme)
    readonly property color tabFg: tabTheme === "light" ? "#000000" : tabTheme === "dark" ? "#e8e8e8" : Kirigami.Theme.textColor
    readonly property color tabBg: tabTheme === "light" ? "#ffffff" : tabTheme === "dark" ? "#1e1e1e" : Kirigami.Theme.backgroundColor

    // Standard notation above the tab: off by default (made for guitarists).
    property bool showNotation: score.configValue("ShowNotation") === "true"
    onShowNotationChanged: score.setConfigValue("ShowNotation", showNotation ? "true" : "false")
    Kirigami.Action {
        id: notationAction
        text: i18nc("@action", "Standard Notation")
        icon.name: "music-note-16th"
        checkable: true
        checked: root.showNotation
        onToggled: root.showNotation = checked
    }

    // Zoom of the score view in percent (stored in KConfig).
    property int zoomPercent: parseInt(score.configValue("Zoom")) || 100
    onZoomPercentChanged: score.setConfigValue("Zoom", String(zoomPercent))
    function setZoom(p) { zoomPercent = Math.max(50, Math.min(200, Math.round(p / 5) * 5)) }
    Kirigami.Action { id: zoomInAction; text: i18nc("@action", "Zoom In"); icon.name: "zoom-in"; shortcut: StandardKey.ZoomIn; onTriggered: root.setZoom(root.zoomPercent + 10) }
    Kirigami.Action { id: zoomOutAction; text: i18nc("@action", "Zoom Out"); icon.name: "zoom-out"; shortcut: StandardKey.ZoomOut; onTriggered: root.setZoom(root.zoomPercent - 10) }
    Kirigami.Action { id: zoomResetAction; text: i18nc("@action", "Actual Size"); icon.name: "zoom-original"; shortcut: "Ctrl+0"; onTriggered: root.setZoom(100) }
    Kirigami.Action {
        id: zoomSliderAction
        displayComponent: RowLayout {
            QQC2.ToolButton { icon.name: "zoom-out"; display: QQC2.AbstractButton.IconOnly; onClicked: root.setZoom(root.zoomPercent - 10); focusPolicy: Qt.NoFocus }
            QQC2.Slider {
                Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                from: 50; to: 200; stepSize: 5
                value: root.zoomPercent
                focusPolicy: Qt.NoFocus
                onMoved: root.setZoom(value)
                QQC2.ToolTip.text: i18n("Zoom (Ctrl+Mouse Wheel)")
                QQC2.ToolTip.visible: hovered
            }
            QQC2.ToolButton { icon.name: "zoom-in"; display: QQC2.AbstractButton.IconOnly; onClicked: root.setZoom(root.zoomPercent + 10); focusPolicy: Qt.NoFocus }
            QQC2.Label { text: i18nc("zoom percentage", "%1 %", root.zoomPercent); Layout.preferredWidth: Kirigami.Units.gridUnit * 2.5 }
        }
    }

    QQC2.ActionGroup { id: themeGroup }
    Kirigami.Action { id: themeAutoAction; text: i18nc("@action tab colours", "Automatic"); checkable: true; checked: root.tabTheme === "auto"; QQC2.ActionGroup.group: themeGroup; onTriggered: root.tabTheme = "auto" }
    Kirigami.Action { id: themeLightAction; text: i18nc("@action tab colours", "Light (Black on White)"); checkable: true; checked: root.tabTheme === "light"; QQC2.ActionGroup.group: themeGroup; onTriggered: root.tabTheme = "light" }
    Kirigami.Action { id: themeDarkAction; text: i18nc("@action tab colours", "Dark (White on Black)"); checkable: true; checked: root.tabTheme === "dark"; QQC2.ActionGroup.group: themeGroup; onTriggered: root.tabTheme = "dark" }

    // Track colour from the file, unless it would vanish against the background (black tracks in a dark theme):
    // then the text colour, which is the same idea inverted.
    function trackColor(name) {
        const c = Qt.color(name), bg = Kirigami.Theme.backgroundColor
        return Math.hypot(c.r - bg.r, c.g - bg.g, c.b - bg.b) < 0.35 ? Kirigami.Theme.textColor : c
    }

    // Level of value `v` in a list of values present in the selection.
    function lvlIn(list, v) {
        if (!list || !list.includes(v)) return 0
        return list.length === 1 ? 2 : 1
    }

    readonly property var trackInfo: JSON.parse(score.trackInfo || "[]")
    readonly property var barInfo: JSON.parse(score.barInfo || "{}")

    component PanelButton: QQC2.ToolButton {
        display: QQC2.AbstractButton.IconOnly
        focusPolicy: Qt.NoFocus
        QQC2.ToolTip.text: action ? action.text : ""
        QQC2.ToolTip.visible: hovered
    }
    Kirigami.Action { id: moveTrackUpAction; text: i18nc("@action", "Move Track Up"); icon.name: "go-up"; enabled: score.loaded && score.track > 0; onTriggered: score.moveTrack(-1) }
    Kirigami.Action { id: moveTrackDownAction; text: i18nc("@action", "Move Track Down"); icon.name: "go-down"; enabled: score.loaded && score.track < root.trackInfo.length - 1; onTriggered: score.moveTrack(1) }

    function renameTrack(i) {
        renameDialog.index = i
        renameField.text = trackInfo[i] ? trackInfo[i].name : ""
        renameDialog.open()
        renameField.forceActiveFocus()
        renameField.selectAll()
    }

    Kirigami.PromptDialog {
        id: renameDialog
        property int index: 0
        title: i18nc("@title:dialog", "Rename Track")
        standardButtons: Kirigami.Dialog.Ok | Kirigami.Dialog.Cancel
        QQC2.TextField {
            id: renameField
            maximumLength: 40
            onAccepted: renameDialog.accept()
        }
        onAccepted: score.renameTrack(index, renameField.text)
    }

    TrackDialog { id: trackDialog; score: score }

    Kirigami.Dialog {
        id: songInfoDialog
        title: i18nc("@title:window", "Song Information")
        standardButtons: Kirigami.Dialog.Ok | Kirigami.Dialog.Cancel
        preferredWidth: Kirigami.Units.gridUnit * 28
        padding: Kirigami.Units.largeSpacing
        // Same order as score.songInfo().
        readonly property var labels: [i18nc("@label:textbox", "Title:"), i18nc("@label:textbox", "Subtitle:"),
            i18nc("@label:textbox", "Artist:"), i18nc("@label:textbox", "Album:"), i18nc("@label:textbox", "Lyrics by:"),
            i18nc("@label:textbox", "Music by:"), i18nc("@label:textbox", "Copyright:"), i18nc("@label:textbox", "Tab by:"),
            i18nc("@label:textbox", "Instructions:")]
        onOpened: {
            const v = score.songInfo()
            for (let i = 0; i < fields.count; i++) fields.itemAt(i).text = v[i]
            notice.text = v[9]
            fields.itemAt(0).forceActiveFocus()
        }
        onAccepted: {
            const v = []
            for (let i = 0; i < fields.count; i++) v.push(fields.itemAt(i).text)
            v.push(notice.text)
            score.setSongInfo(v)
        }
        Kirigami.FormLayout {
            Repeater {
                id: fields
                model: songInfoDialog.labels
                QQC2.TextField {
                    required property string modelData
                    Kirigami.FormData.label: modelData
                    Layout.fillWidth: true
                    onAccepted: songInfoDialog.accept()
                }
            }
            QQC2.TextArea {
                id: notice
                Kirigami.FormData.label: i18nc("@label:textbox", "Notice:")
                Layout.fillWidth: true
                Layout.preferredHeight: Kirigami.Units.gridUnit * 4
                wrapMode: TextEdit.Wrap
            }
        }
    }
    Kirigami.PromptDialog {
        id: instrDialog
        title: i18nc("@title:window", "Instrument Change")
        standardButtons: Kirigami.Dialog.Ok | Kirigami.Dialog.Cancel
        customFooterActions: [ Kirigami.Action {
            text: i18nc("@action:button", "Remove")
            icon.name: "edit-delete"
            enabled: root.st.instrChange >= 0
            onTriggered: { score.editOp("instr:-1"); instrDialog.close() }
        } ]
        onOpened: instrBox.currentIndex = root.st.instrChange >= 0 ? root.st.instrChange : root.st.program
        onAccepted: score.editOp("instr:" + instrBox.currentIndex)
        QQC2.ComboBox {
            id: instrBox
            model: score.gmNames().map((n, i) => (i + 1) + ". " + n)
        }
    }
    Kirigami.PromptDialog {
        id: markerDialog
        title: i18nc("@title:window", "Marker")
        standardButtons: Kirigami.Dialog.Ok | Kirigami.Dialog.Cancel
        customFooterActions: [ Kirigami.Action {
            text: i18nc("@action:button", "Remove")
            icon.name: "edit-delete"
            enabled: (root.st.marker || "") !== ""
            onTriggered: { score.editOp("marker:"); markerDialog.close() }
        } ]
        onOpened: { markerField.text = root.st.marker || ""; markerField.forceActiveFocus(); markerField.selectAll() }
        onAccepted: score.editOp("marker:" + markerField.text)
        QQC2.TextField {
            id: markerField
            placeholderText: i18nc("@info:placeholder", "Section name, e.g. Chorus")
            onAccepted: markerDialog.accept()
        }
    }
    Kirigami.PromptDialog {
        id: beatTextDialog
        title: i18nc("@title:window", "Text")
        standardButtons: Kirigami.Dialog.Ok | Kirigami.Dialog.Cancel
        customFooterActions: [ Kirigami.Action {
            text: i18nc("@action:button", "Remove")
            icon.name: "edit-delete"
            enabled: (root.st.beatText || "") !== ""
            onTriggered: { score.editOp("text:"); beatTextDialog.close() }
        } ]
        onOpened: { beatTextField.text = root.st.beatText || ""; beatTextField.forceActiveFocus(); beatTextField.selectAll() }
        onAccepted: score.editOp("text:" + beatTextField.text)
        QQC2.TextField {
            id: beatTextField
            placeholderText: i18nc("@info:placeholder", "Text above this beat, e.g. let ring")
            onAccepted: beatTextDialog.accept()
        }
    }
    Kirigami.Action { id: beatTextAction; text: (root.st.beatText || "") !== "" ? i18nc("@action", "Text: %1…", root.st.beatText) : i18nc("@action", "Text…"); icon.name: "insert-text"; enabled: score.loaded; onTriggered: beatTextDialog.open() }
    Kirigami.Action { id: markerAction; text: (root.st.marker || "") !== "" ? i18nc("@action", "Marker: %1…", root.st.marker) : i18nc("@action", "Marker…"); icon.name: "bookmark-new"; enabled: score.loaded; onTriggered: markerDialog.open() }
    Kirigami.Action { id: addTrackAction; text: i18nc("@action", "Add Track…"); icon.name: "list-add"; enabled: score.loaded; onTriggered: trackDialog.openNew() }
    Kirigami.Action { id: trackPropsAction; text: i18nc("@action", "Track Properties…"); icon.name: "document-properties"; enabled: score.loaded; onTriggered: trackDialog.openEdit(score.track) }
    Kirigami.Action { id: renameTrackAction; text: i18nc("@action", "Rename Track…"); icon.name: "edit-rename"; shortcut: "F2"; enabled: score.loaded; onTriggered: root.renameTrack(score.track) }
    Kirigami.Action { id: removeTrackAction; text: i18nc("@action", "Delete Track"); icon.name: "edit-delete"; enabled: score.loaded && root.trackInfo.length > 1; onTriggered: score.removeTrack(score.track) }

    component PaletteSection: Kirigami.Heading {
        level: 5
        opacity: 0.7
        Layout.topMargin: Kirigami.Units.smallSpacing
        Layout.leftMargin: Kirigami.Units.smallSpacing
    }
    component PaletteGrid: GridLayout {
        columns: 4
        columnSpacing: 0
        rowSpacing: 0
        Layout.leftMargin: Kirigami.Units.smallSpacing
    }
    component PalButton: QQC2.ToolButton {
        property string op
        property string tip
        property var act: null
        readonly property string keys: act && act.shortcut ? String(act.shortcut) : ""
        // 0/false = none, 1 = some of the selection, 2/true = all of it
        property var on: 0
        readonly property int lvl: on === true ? 2 : (typeof on === "number" ? on : 0)
        property bool music: false
        font.family: music ? "Noto Music" : Kirigami.Theme.defaultFont.family
        font.pixelSize: music ? Math.round(Kirigami.Units.gridUnit * 1.05) : Kirigami.Theme.defaultFont.pixelSize
        // Checkable so the style draws the pressed state; the binding is restored after a click.
        checkable: true
        checked: lvl > 0
        opacity: lvl === 1 ? 0.55 : 1
        enabled: score.loaded
        focusPolicy: Qt.NoFocus
        Layout.preferredWidth: Kirigami.Units.gridUnit * 1.9
        Layout.preferredHeight: Kirigami.Units.gridUnit * 1.7
        padding: 0
        onClicked: {
            score.editOp(op)
            checked = Qt.binding(() => lvl > 0)
            score.forceActiveFocus()
        }
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
        QQC2.ToolTip.text: keys !== "" ? i18nc("tooltip: action (shortcut)", "%1 (%2)", tip, keys) : tip
    }

    // Context-menu entry for an edit op; `on` (palette level) makes it a check item.
    component OpItem: QQC2.MenuItem {
        property string op
        property var on: undefined
        readonly property int lvl: on === true ? 2 : (typeof on === "number" ? on : 0)
        checkable: on !== undefined
        checked: lvl > 0
        enabled: score.loaded
        onTriggered: {
            if (!action) score.editOp(op)
            checked = Qt.binding(() => lvl > 0)
        }
    }

    component EditAction: Kirigami.Action {
        property string op
        enabled: score.loaded
        onTriggered: score.editOp(op)
    }
    Kirigami.Action { id: undoAction; text: i18nc("@action", "Undo"); icon.name: "edit-undo"; shortcut: StandardKey.Undo; enabled: score.canUndo; onTriggered: score.undo() }
    Kirigami.Action { id: redoAction; text: i18nc("@action", "Redo"); icon.name: "edit-redo"; shortcut: StandardKey.Redo; enabled: score.canRedo; onTriggered: score.redo() }
    EditAction { id: longerAction; op: "longer"; text: i18nc("@action note duration", "Longer"); shortcut: "+" }
    EditAction { id: shorterAction; op: "shorter"; text: i18nc("@action note duration", "Shorter"); shortcut: "-" }
    EditAction { id: dottedAction; op: "dotted"; text: i18nc("@action", "Dotted"); shortcut: "." }
    EditAction { id: tripletAction; op: "triplet"; text: i18nc("@action", "Triplet") }
    EditAction { id: deadAction; op: "dead"; text: i18nc("@action", "Dead Note"); shortcut: "X" }
    EditAction { id: tieAction; op: "tie"; text: i18nc("@action", "Tie Note"); shortcut: "L" }
    EditAction { id: tieBeatAction; op: "tieBeat"; text: i18nc("@action", "Tie Beat"); shortcut: "Shift+L" }
    EditAction { id: ghostAction; op: "ghost"; text: i18nc("@action", "Ghost Note"); shortcut: "O" }
    EditAction { id: accentAction; op: "accent"; text: i18nc("@action", "Accented Note"); shortcut: ";" }
    EditAction { id: heavyAccentAction; op: "heavyAccent"; text: i18nc("@action", "Heavily Accented Note"); shortcut: ":" }
    EditAction { id: staccatoAction; op: "staccato"; text: i18nc("@action", "Staccato"); shortcut: "!" }
    EditAction { id: semiUpAction; op: "semiUp"; text: i18nc("@action", "Semitone Up"); shortcut: "Alt+Shift+Up" }
    EditAction { id: semiDownAction; op: "semiDown"; text: i18nc("@action", "Semitone Down"); shortcut: "Alt+Shift+Down" }
    EditAction { id: octUpAction; op: "octUp"; text: i18nc("@action", "Octave Up"); shortcut: "Alt+Shift+PgUp" }
    EditAction { id: octDownAction; op: "octDown"; text: i18nc("@action", "Octave Down"); shortcut: "Alt+Shift+PgDown" }
    EditAction { id: stringUpAction; op: "stringUp"; text: i18nc("@action", "Move to Higher String"); shortcut: "Alt+Up" }
    EditAction { id: stringDownAction; op: "stringDown"; text: i18nc("@action", "Move to Lower String"); shortcut: "Alt+Down" }
    EditAction { id: pickDownAction; op: "pickDown"; text: i18nc("@action", "Pick Stroke Down"); shortcut: "Shift+D" }
    EditAction { id: pickUpAction; op: "pickUp"; text: i18nc("@action", "Pick Stroke Up"); shortcut: "Shift+U" }
    EditAction { id: restAction; op: "rest"; text: i18nc("@action", "Rest"); shortcut: "R" }
    EditAction { id: insertBeatAction; op: "insertBeat"; text: i18nc("@action", "Insert Beat"); shortcut: "Ins" }
    EditAction { id: deleteBeatAction; op: "deleteBeat"; text: i18nc("@action", "Delete Beat"); shortcut: "Shift+Del" }
    EditAction { id: insertBarAction; op: "insertBar"; text: i18nc("@action", "Insert Bar Before"); shortcut: "Ctrl+Ins" }
    EditAction { id: appendBarAction; op: "appendBar"; text: i18nc("@action", "Insert Bar After"); shortcut: "Ctrl+Shift+Ins" }
    EditAction { id: deleteBarAction; op: "deleteBar"; text: i18nc("@action", "Delete Bar"); shortcut: "Ctrl+Shift+Del" }

    Kirigami.Action {
        id: playAction
        text: score.playing ? i18nc("@action", "Pause") : i18nc("@action", "Play")
        icon.name: score.playing ? "media-playback-pause" : "media-playback-start"
        enabled: score.loaded && score.soundError === ""
        shortcut: "Space"
        onTriggered: score.togglePlay()
    }
    Kirigami.Action {
        id: stopAction
        text: i18nc("@action", "Stop")
        icon.name: "media-playback-stop"
        enabled: score.loaded
        shortcut: "Escape"
        onTriggered: score.stop()
    }
    Kirigami.Action {
        id: loopAction
        text: i18nc("@action", "Loop Selection")
        icon.name: "media-repeat-all"
        checkable: true
        checked: score.looping
        enabled: score.loaded
        shortcut: "Ctrl+L"
        onTriggered: score.setLoop(checked)
    }
    Kirigami.Action {
        id: metronomeAction
        text: i18nc("@action", "Metronome")
        icon.name: "chronometer"
        checkable: true
        shortcut: "Ctrl+M"
        onToggled: score.setMetronome(checked)
    }
    Kirigami.Action {
        id: countInAction
        text: i18nc("@action", "Count-In")
        icon.name: "chronometer-start"
        checkable: true
        onToggled: score.setCountIn(checked)
    }
    Kirigami.Action {
        id: quitAction
        text: i18nc("@action", "Quit")
        icon.name: "application-exit"
        shortcut: StandardKey.Quit
        onTriggered: root.close()
    }
    Kirigami.Action {
        id: settingsAction
        text: i18nc("@action", "Configure Plektrum…")
        icon.name: "configure"
        shortcut: StandardKey.Preferences
        onTriggered: root.pageStack.pushDialogLayer(settingsPage)
    }
    Kirigami.Action {
        id: donateAction
        // Plektrum is built on KDE Frameworks; donations go to KDE.
        text: i18nc("@action", "Donate to KDE…")
        icon.name: "donate-symbolic"
        onTriggered: Qt.openUrlExternally("https://kde.org/donate")
    }
    Kirigami.Action {
        id: aboutAction
        text: i18nc("@action", "About Plektrum")
        icon.name: "help-about"
        onTriggered: root.pageStack.pushDialogLayer(aboutPage)
    }

            Kirigami.Action {
        id: speedAction
        displayComponent: RowLayout {
            QQC2.Label { text: i18nc("@label playback tempo", "Tempo:") }
            QQC2.SpinBox {
                id: tempoBox
                from: 10; to: 400; stepSize: 5; value: score.tempo
                editable: true
                textFromValue: (v) => i18nc("tempo in beats per minute", "%1 BPM", v)
                valueFromText: (t) => parseInt(t)
                onValueModified: score.setSpeed(value)
                Connections {
                    target: score
                    function onTempoChanged() { tempoBox.value = score.tempo }
                }
            }
        }
    }
    Kirigami.Action {
        id: statusAction
        displayComponent: QQC2.Label {
            text: score.status
            leftPadding: Kirigami.Units.largeSpacing
        }
    }

    Component {
        id: settingsPage
        FormCard.FormCardPage {
            title: i18nc("@title:window", "Configure Plektrum")
            FormCard.FormHeader { title: i18nc("@title:group", "General") }
            FormCard.FormCard {
                FormCard.FormComboBoxDelegate {
                    id: languageBox
                    text: i18nc("@label:listbox", "Language")
                    description: i18n("Takes effect when Plektrum is started again.")
                    textRole: "name"
                    valueRole: "code"
                    // Native names on purpose: findable whatever language is showing.
                    model: [{ code: "", name: i18n("System Language") }, { code: "en_GB", name: "English (UK)" },
                            { code: "de", name: "Deutsch" }, { code: "fr", name: "Français" }]
                    Component.onCompleted: currentIndex = Math.max(0, indexOfValue(score.configValue("Language") || ""))
                    onActivated: score.setConfigValue("Language", currentValue)
                }
            }
            FormCard.FormHeader { title: i18nc("@title:group", "Sound") }
            FormCard.FormCard {
                FormCard.FormTextDelegate {
                    text: i18nc("@label", "SoundFont")
                    description: score.soundFont !== "" ? score.soundFont : i18n("None selected")
                }
                FormCard.FormDelegateSeparator {}
                FormCard.FormButtonDelegate {
                    text: i18nc("@action:button", "Choose SoundFont…")
                    icon.name: "document-open"
                    onClicked: soundFontDialog.open()
                }
            }
            FormCard.FormCard {
                Layout.topMargin: Kirigami.Units.largeSpacing
                FormCard.FormTextDelegate {
                    text: i18n("A SoundFont holds the recorded instrument sounds used for playback. Files ending in .sf2 or .sf3 work. Your distribution may offer more as packages.")
                    textItem.wrapMode: Text.Wrap
                }
            }
        }
    }

    FileDialog {
        id: soundFontDialog
        title: i18nc("@title:window", "Choose SoundFont")
        nameFilters: [i18n("SoundFonts (*.sf2 *.sf3)"), i18n("All files (*)")]
        currentFolder: "file:///usr/share/soundfonts"
        onAccepted: score.chooseSoundFont(root.toPath(selectedFile))
    }

    Component {
        id: aboutPage
        // No donate link here: the page would add "?app=plektrum"; Help → Donate to KDE has the plain one.
        FormCard.AboutPage { aboutData: About; donateUrl: "" }
    }

    menuBar: QQC2.MenuBar {
        QQC2.Menu {
            title: i18nc("@title:menu", "&File")
            QQC2.MenuItem { action: newAction }
            QQC2.MenuItem { action: openAction }
            QQC2.Menu {
                id: recentMenu
                title: i18nc("@title:menu", "Open &Recent")
                enabled: score.recent.length > 0
                Instantiator {
                    model: score.recent
                    delegate: QQC2.MenuItem {
                        required property string modelData
                        text: modelData.split("/").pop()
                        onTriggered: root.openRecent(modelData)
                    }
                    onObjectAdded: (index, object) => recentMenu.insertItem(index, object)
                    onObjectRemoved: (index, object) => recentMenu.removeItem(object)
                }
                QQC2.MenuSeparator {}
                QQC2.MenuItem {
                    text: i18nc("@action", "Clear List")
                    icon.name: "edit-clear-history"
                    onTriggered: score.clearRecent()
                }
            }
            QQC2.MenuItem { action: saveAction }
            QQC2.MenuItem { action: saveAsAction }
            QQC2.MenuSeparator {}
            QQC2.MenuItem { action: quitAction }
        }
        QQC2.Menu {
            title: i18nc("@title:menu", "&Edit")
            QQC2.MenuItem { action: undoAction }
            QQC2.MenuItem { action: redoAction }
            QQC2.MenuSeparator {}
            QQC2.MenuItem { action: insertBeatAction }
            QQC2.MenuItem { action: deleteBeatAction }
            QQC2.MenuItem { action: beatTextAction }
            QQC2.MenuSeparator {}
            QQC2.MenuItem { action: insertBarAction }
            QQC2.MenuItem { action: appendBarAction }
            QQC2.MenuItem { action: deleteBarAction }
            QQC2.MenuItem { action: markerAction }
        }
        QQC2.Menu {
            title: i18nc("@title:menu", "&Note")
            QQC2.MenuItem { action: longerAction }
            QQC2.MenuItem { action: shorterAction }
            QQC2.MenuItem { action: dottedAction }
            QQC2.MenuItem { action: tripletAction }
            QQC2.MenuSeparator {}
            QQC2.MenuItem { action: restAction }
            QQC2.MenuItem { action: deadAction }
            QQC2.MenuItem { action: ghostAction }
            QQC2.MenuItem { action: tieAction }
            QQC2.MenuItem { action: tieBeatAction }
            QQC2.MenuSeparator {}
            QQC2.MenuItem { action: accentAction }
            QQC2.MenuItem { action: heavyAccentAction }
            QQC2.MenuItem { action: staccatoAction }
            QQC2.MenuSeparator {}
            QQC2.MenuItem { action: semiUpAction }
            QQC2.MenuItem { action: semiDownAction }
            QQC2.MenuItem { action: octUpAction }
            QQC2.MenuItem { action: octDownAction }
            QQC2.MenuItem { action: stringUpAction }
            QQC2.MenuItem { action: stringDownAction }
            QQC2.MenuSeparator {}
            QQC2.MenuItem { action: pickDownAction }
            QQC2.MenuItem { action: pickUpAction }
        }
        QQC2.Menu {
            title: i18nc("@title:menu", "&Track")
            QQC2.MenuItem { action: addTrackAction }
            QQC2.MenuItem { action: trackPropsAction }
            QQC2.MenuItem { action: renameTrackAction }
            QQC2.MenuItem { action: moveTrackUpAction }
            QQC2.MenuItem { action: moveTrackDownAction }
            QQC2.MenuItem { action: removeTrackAction }
        }
        QQC2.Menu {
            title: i18nc("@title:menu", "&View")
            QQC2.MenuItem { action: notationAction }
            QQC2.MenuSeparator {}
            QQC2.MenuItem { action: zoomInAction }
            QQC2.MenuItem { action: zoomOutAction }
            QQC2.MenuItem { action: zoomResetAction }
            QQC2.MenuSeparator {}
            QQC2.Menu {
                title: i18nc("@title:menu", "Tab Colours")
                QQC2.MenuItem { action: themeAutoAction }
                QQC2.MenuItem { action: themeLightAction }
                QQC2.MenuItem { action: themeDarkAction }
            }
        }
        QQC2.Menu {
            title: i18nc("@title:menu", "&Playback")
            QQC2.MenuItem { action: playAction }
            QQC2.MenuItem { action: stopAction }
            QQC2.MenuSeparator {}
            QQC2.MenuItem { action: loopAction }
            QQC2.MenuItem { action: metronomeAction }
            QQC2.MenuItem { action: countInAction }
        }
        QQC2.Menu {
            title: i18nc("@title:menu", "&Settings")
            QQC2.MenuItem { action: settingsAction }
        }
        QQC2.Menu {
            title: i18nc("@title:menu", "&Help")
            QQC2.MenuItem { action: donateAction }
            QQC2.MenuItem { action: aboutAction }
        }
    }

    FileDialog {
        id: fileDialog
        title: i18nc("@title:window", "Open Tablature")
        nameFilters: [i18n("Guitar Pro files (*.gp3 *.gp4 *.gp5)"), i18n("All files (*)")]
        onAccepted: score.open(root.toPath(selectedFile))
    }

    Timer {
        interval: 30
        running: score.playing
        repeat: true
        onTriggered: score.tick()
    }

    Component.onCompleted: {
        score.initSound()
        const args = Qt.application.arguments
        if (args.length > 1) score.open(args[args.length - 1])
    }

    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.ToolBar
    pageStack.initialPage: Kirigami.Page {
        id: page
        padding: 0
        title: score.loaded ? score.title : i18n("No file open")
        // The song title opens the song information; it looks like a plain title until hovered.
        titleDelegate: songTitleButton
        Component {
            id: songTitleButton
            QQC2.ToolButton {
                contentItem: Kirigami.Heading { text: page.title; level: 1; elide: Text.ElideRight }
                hoverEnabled: score.loaded
                focusPolicy: Qt.NoFocus
                // The large heading plus button padding made the hover frame taller than the toolbar.
                verticalPadding: 0
                horizontalPadding: Kirigami.Units.smallSpacing
                onClicked: if (score.loaded) songInfoDialog.open()
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                QQC2.ToolTip.text: i18n("Song information")
            }
        }
        actions: [
            newAction, openAction, playAction, stopAction, loopAction, metronomeAction, countInAction, speedAction, zoomSliderAction, statusAction
        ]

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            Kirigami.InlineMessage {
                Layout.fillWidth: true
                type: Kirigami.MessageType.Warning
                visible: score.soundError !== ""
                text: i18n("Sound is not available: %1", score.soundError)
                actions: [ Kirigami.Action { text: i18nc("@action:button", "Choose SoundFont…"); icon.name: "document-open"; onTriggered: soundFontDialog.open() } ]
                position: Kirigami.InlineMessage.Position.Header
            }
            Kirigami.InlineMessage {
                Layout.fillWidth: true
                type: Kirigami.MessageType.Error
                visible: score.error !== ""
                text: score.error
                showCloseButton: true
                position: Kirigami.InlineMessage.Position.Header
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                RowLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 0

                    // Edit palette (GP-style; buttons light up for the selected bar/beat/note)
                    QQC2.ScrollView {
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 8.6
                        Layout.fillHeight: true
                        visible: score.loaded
                        contentWidth: availableWidth
                        ColumnLayout {
                            width: parent.width
                            spacing: 0

                            PaletteSection { text: i18nc("@title palette section", "Bar") }
                            PaletteGrid {
                                PalButton { text: "𝄆"; music: true; op: "repeatOpen"; tip: i18n("Repeat start"); on: root.st.repeatOpen }
                                PalButton { text: "𝄇"; music: true; op: "repeatClose"; tip: i18n("Repeat end"); on: root.st.repeatClose }
                                PalButton { text: "𝄁"; music: true; op: "doubleBar"; tip: i18n("Double bar line"); on: root.st.doubleBar }
                                PalButton {
                                    text: (root.st.tripletFeel || []).includes(2) ? "𝅘𝅥𝅯³" : "𝅘𝅥𝅮³"; music: true; op: "tripletFeel"
                                    tip: i18n("Triplet feel (off / eighths / sixteenths)")
                                    on: { const f = root.st.tripletFeel || []; return f.some(x => x > 0) ? (f.every(x => x > 0) ? 2 : 1) : 0 }
                                }
                            }

                            PaletteSection { text: i18nc("@title palette section", "Duration") }
                            PaletteGrid {
                                Repeater {
                                    model: [[1, "𝅝", i18n("Whole note")], [2, "𝅗𝅥", i18n("Half note")], [4, "𝅘𝅥", i18n("Quarter note")],
                                            [8, "𝅘𝅥𝅮", i18n("Eighth note")], [16, "𝅘𝅥𝅯", i18n("Sixteenth note")], [32, "𝅘𝅥𝅰", i18n("Thirty-second note")],
                                            [64, "𝅘𝅥𝅱", i18n("Sixty-fourth note")]]
                                    PalButton {
                                        required property var modelData
                                        text: modelData[1]; music: true
                                        op: "dur:" + modelData[0]
                                        tip: modelData[2]
                                        on: root.lvlIn(root.st.duration, modelData[0])
                                    }
                                }
                                PalButton { text: "𝄽"; music: true; op: "rest"; act: restAction; tip: i18n("Rest"); on: root.st.rest }
                                PalButton { text: "•"; op: "dotted"; act: dottedAction; tip: i18n("Dotted"); on: root.st.dotted }
                                PalButton { text: "3"; op: "triplet"; act: tripletAction; tip: i18n("Triplet"); on: root.st.triplet; font.italic: true }
                                PalButton { text: "⁀"; op: "tie"; act: tieAction; tip: i18n("Tie"); on: root.st.tie }
                            }

                            PaletteSection { text: i18nc("@title palette section", "Dynamics") }
                            PaletteGrid {
                                Repeater {
                                    model: [[1, "𝆏𝆏𝆏"], [2, "𝆏𝆏"], [3, "𝆏"], [4, "𝆐𝆏"], [5, "𝆐𝆑"], [6, "𝆑"], [7, "𝆑𝆑"], [8, "𝆑𝆑𝆑"]]
                                    PalButton {
                                        required property var modelData
                                        text: modelData[1]; music: true
                                        op: "dyn:" + modelData[0]
                                        tip: ["ppp", "pp", "p", "mp", "mf", "f", "ff", "fff"][modelData[0] - 1]
                                        on: root.lvlIn(root.st.dynamic, modelData[0])
                                    }
                                }
                            }

                            PaletteSection { text: i18nc("@title palette section", "Effects") }
                            PaletteGrid {
                                PalButton { text: "( )"; op: "ghost"; act: ghostAction; tip: i18n("Ghost note"); on: root.st.ghost }
                                PalButton { text: ">"; op: "accent"; act: accentAction; tip: i18n("Accented note"); on: root.st.accent }
                                PalButton { text: "^"; op: "heavyAccent"; act: heavyAccentAction; tip: i18n("Heavily accented note"); on: root.st.heavyAccent }
                                PalButton { text: "·"; op: "staccato"; act: staccatoAction; tip: i18n("Staccato"); on: root.st.staccato }
                                PalButton { text: "gr"; op: "grace"; tip: i18n("Grace note"); on: root.st.grace; font.italic: true }
                                PalButton { text: "LR"; op: "letRing"; tip: i18n("Let ring"); on: root.st.letRing }
                                PalButton { text: "PM"; op: "palmMute"; tip: i18n("Palm mute"); on: root.st.palmMute }
                                PalButton { text: "x"; op: "dead"; act: deadAction; tip: i18n("Dead note"); on: root.st.dead }
                                PalButton { text: "◇"; op: "naturalHarmonic"; tip: i18n("Natural harmonic"); on: root.st.naturalHarmonic }
                                PalButton { text: "◆"; op: "artificialHarmonic"; tip: i18n("Artificial harmonic"); on: root.st.artificialHarmonic }
                                PalButton { text: "⤴"; op: "bend"; tip: i18n("Bend (full)"); on: root.st.bend }
                                PalButton { text: "∨"; op: "tremoloBar"; tip: i18n("Tremolo bar (dip)"); on: root.st.tremoloBar }
                                PalButton { text: "~"; op: "vibrato"; tip: i18n("Vibrato"); on: root.st.vibrato }
                                PalButton { text: "H"; op: "hammer"; tip: i18n("Hammer-on / pull-off"); on: root.st.hammer }
                                PalButton { text: "/"; op: "slideShift"; tip: i18n("Shift slide"); on: root.st.slideShift }
                                PalButton { text: "/⁀"; op: "slideLegato"; tip: i18n("Legato slide"); on: root.st.slideLegato }
                                PalButton { text: "⇗"; op: "slideInBelow"; tip: i18n("Slide in from below"); on: root.st.slideInBelow }
                                PalButton { text: "⇘"; op: "slideInAbove"; tip: i18n("Slide in from above"); on: root.st.slideInAbove }
                                PalButton { text: "↘"; op: "slideOutDown"; tip: i18n("Slide out downwards"); on: root.st.slideOutDown }
                                PalButton { text: "↗"; op: "slideOutUp"; tip: i18n("Slide out upwards"); on: root.st.slideOutUp }
                                PalButton { text: "T"; op: "tap"; tip: i18n("Tapping"); on: root.st.tap }
                                PalButton { text: "S"; op: "slap"; tip: i18n("Slap"); on: root.st.slap }
                                PalButton { text: "P"; op: "pop"; tip: i18n("Pop"); on: root.st.pop }
                                PalButton { text: "tr"; op: "trill"; tip: i18n("Trill"); on: root.st.trill; font.italic: true }
                                PalButton { text: "𝆄"; music: true; op: "strokeDown"; tip: i18n("Strum down"); on: root.st.strokeDown }
                                PalButton { text: "𝆃"; music: true; op: "strokeUp"; tip: i18n("Strum up"); on: root.st.strokeUp }
                                PalButton { text: "rasg"; op: "rasgueado"; tip: i18n("Rasgueado"); on: root.st.rasgueado; font.italic: true }
                                PalButton { text: "≡"; op: "tremoloPicking"; tip: i18n("Tremolo picking"); on: root.st.tremoloPicking }
                                PalButton { text: "⊓"; op: "pickDown"; act: pickDownAction; tip: i18n("Pick stroke down"); on: root.st.pickDown }
                                PalButton { text: "V"; op: "pickUp"; act: pickUpAction; tip: i18n("Pick stroke up"); on: root.st.pickUp }
                                PalButton { text: "𝆒"; music: true; op: "fadeIn"; tip: i18n("Fade in"); on: root.st.fadeIn }
                            }
                            Item { Layout.fillHeight: true }
                        }
                    }

                    Kirigami.Separator { Layout.fillHeight: true; visible: score.loaded }

                    // Tab view
                    QQC2.ScrollView {
                        id: scroller
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        // Only paint the tab colours behind an open song; the start screen uses the window theme.
                        background: Rectangle { color: score.loaded ? root.tabBg : "transparent" }
                        Kirigami.Theme.colorSet: Kirigami.Theme.View
                        Kirigami.Theme.inherit: false

                        Flickable {
                            id: flick
                            // Mouse drags select notes; the wheel and scrollbar scroll.
                            interactive: false
                            contentWidth: width
                            contentHeight: Math.max(score.contentHeight, height)
                            clip: true

                            Score {
                                id: score
                                y: flick.contentY
                                width: flick.width
                                height: flick.height
                                scrollY: flick.contentY
                                viewHeight: flick.height
                                onScrollYChanged: update()
                                notation: root.showNotation
                                zoom: root.zoomPercent / 100
                                onZoomChanged: relayout(width)
                                onNotationChanged: relayout(width)
                                fg: root.tabFg
                                bg: root.tabBg
                                accent: Kirigami.Theme.highlightColor
                                onWidthChanged: relayout(width)
                                onFgChanged: relayout(width)
                                onBgChanged: relayout(width)
                                focus: true
                                Keys.onPressed: (event) => { event.accepted = score.key(event.key, event.text, event.modifiers) }
                                onCursorYChanged: {
                                    if (cursorY < flick.contentY || cursorY > flick.contentY + flick.height * 0.6)
                                        flick.contentY = Math.max(0, Math.min(cursorY - 20, flick.contentHeight - flick.height))
                                }
                                WheelHandler {
                                    target: null
                                    onWheel: (ev) => {
                                        if (ev.modifiers & Qt.ControlModifier) {
                                            root.setZoom(root.zoomPercent + (ev.angleDelta.y > 0 ? 10 : -10))
                                            return
                                        }
                                        flick.contentY = Math.max(0, Math.min(flick.contentY - ev.angleDelta.y, flick.contentHeight - flick.height))
                                    }
                                }
                                DragHandler {
                                    target: null
                                    dragThreshold: 4
                                    onActiveChanged: if (active) { score.forceActiveFocus(); score.clickAt(centroid.pressPosition.x, centroid.pressPosition.y, false) }
                                    onCentroidChanged: if (active) score.dragTo(centroid.position.x, centroid.position.y)
                                }
                                TapHandler {
                                    onTapped: (ev, button) => (score.forceActiveFocus(), score.clickAt(ev.position.x, ev.position.y, ev.modifiers & Qt.ShiftModifier))
                                }
                                TapHandler {
                                    acceptedButtons: Qt.RightButton
                                    onTapped: (ev) => { score.forceActiveFocus(); score.contextAt(ev.position.x, ev.position.y); noteMenu.popup() }
                                }
                                QQC2.Menu {
                                    id: noteMenu
                                    QQC2.MenuItem { action: insertBeatAction }
                                    QQC2.MenuItem { action: deleteBeatAction }
                                    QQC2.MenuSeparator {}
                                    QQC2.Menu {
                                        title: i18nc("@title:menu", "Duration")
                                        Repeater {
                                            model: [[1, i18n("Whole note")], [2, i18n("Half note")], [4, i18n("Quarter note")], [8, i18n("Eighth note")],
                                                    [16, i18n("Sixteenth note")], [32, i18n("Thirty-second note")], [64, i18n("Sixty-fourth note")]]
                                            OpItem { required property var modelData; text: modelData[1]; op: "dur:" + modelData[0]; on: root.lvlIn(root.st.duration, modelData[0]) }
                                        }
                                        QQC2.MenuSeparator {}
                                        OpItem { action: dottedAction; on: root.st.dotted }
                                        OpItem { action: tripletAction; on: root.st.triplet }
                                        QQC2.MenuItem { action: longerAction }
                                        QQC2.MenuItem { action: shorterAction }
                                    }
                                    QQC2.Menu {
                                        title: i18nc("@title:menu", "Dynamic")
                                        Repeater {
                                            model: ["ppp", "pp", "p", "mp", "mf", "f", "ff", "fff"]
                                            OpItem { required property int index; required property string modelData; text: modelData; op: "dyn:" + (index + 1); on: root.lvlIn(root.st.dynamic, index + 1) }
                                        }
                                    }
                                    QQC2.Menu {
                                        title: i18nc("@title:menu", "Note")
                                        OpItem { action: ghostAction; on: root.st.ghost }
                                        OpItem { action: accentAction; on: root.st.accent }
                                        OpItem { action: heavyAccentAction; on: root.st.heavyAccent }
                                        OpItem { action: staccatoAction; on: root.st.staccato }
                                        QQC2.MenuSeparator {}
                                        OpItem { action: tieAction; on: root.st.tie }
                                        QQC2.MenuItem { action: tieBeatAction }
                                        OpItem { action: restAction; on: root.st.rest }
                                        OpItem { action: deadAction; on: root.st.dead }
                                        QQC2.MenuSeparator {}
                                        QQC2.MenuItem { action: semiDownAction }
                                        QQC2.MenuItem { action: semiUpAction }
                                        QQC2.MenuItem { action: octDownAction }
                                        QQC2.MenuItem { action: octUpAction }
                                        QQC2.MenuItem { action: stringDownAction }
                                        QQC2.MenuItem { action: stringUpAction }
                                        QQC2.MenuSeparator {}
                                        OpItem { action: pickDownAction; on: root.st.pickDown }
                                        OpItem { action: pickUpAction; on: root.st.pickUp }
                                    }
                                    QQC2.Menu {
                                        title: i18nc("@title:menu", "Effects")
                                        OpItem { text: i18n("Grace Note"); op: "grace"; on: root.st.grace }
                                        OpItem { text: i18n("Trill"); op: "trill"; on: root.st.trill }
                                        OpItem { text: i18n("Tremolo Picking"); op: "tremoloPicking"; on: root.st.tremoloPicking }
                                        QQC2.MenuSeparator {}
                                        OpItem { text: i18n("Let Ring"); op: "letRing"; on: root.st.letRing }
                                        OpItem { text: i18n("Hammer-On / Pull-Off"); op: "hammer"; on: root.st.hammer }
                                        OpItem { text: i18n("Tapping"); op: "tap"; on: root.st.tap }
                                        OpItem { text: i18n("Slap"); op: "slap"; on: root.st.slap }
                                        OpItem { text: i18n("Pop"); op: "pop"; on: root.st.pop }
                                        OpItem { text: i18n("Palm Mute"); op: "palmMute"; on: root.st.palmMute }
                                        QQC2.MenuSeparator {}
                                        OpItem { text: i18n("Bend"); op: "bend"; on: root.st.bend }
                                        QQC2.Menu {
                                            title: i18nc("@title:menu", "Slide")
                                            OpItem { text: i18n("Shift Slide"); op: "slideShift"; on: root.st.slideShift }
                                            OpItem { text: i18n("Legato Slide"); op: "slideLegato"; on: root.st.slideLegato }
                                            OpItem { text: i18n("Slide In from Below"); op: "slideInBelow"; on: root.st.slideInBelow }
                                            OpItem { text: i18n("Slide In from Above"); op: "slideInAbove"; on: root.st.slideInAbove }
                                            OpItem { text: i18n("Slide Out Downwards"); op: "slideOutDown"; on: root.st.slideOutDown }
                                            OpItem { text: i18n("Slide Out Upwards"); op: "slideOutUp"; on: root.st.slideOutUp }
                                        }
                                        OpItem { text: i18n("Tremolo Bar"); op: "tremoloBar"; on: root.st.tremoloBar }
                                        OpItem { text: i18n("Vibrato"); op: "vibrato"; on: root.st.vibrato }
                                        QQC2.MenuSeparator {}
                                        OpItem { text: i18n("Natural Harmonic"); op: "naturalHarmonic"; on: root.st.naturalHarmonic }
                                        OpItem { text: i18n("Artificial Harmonic"); op: "artificialHarmonic"; on: root.st.artificialHarmonic }
                                        QQC2.MenuSeparator {}
                                        OpItem { text: i18n("Strum Down"); op: "strokeDown"; on: root.st.strokeDown }
                                        OpItem { text: i18n("Strum Up"); op: "strokeUp"; on: root.st.strokeUp }
                                        OpItem { text: i18n("Rasgueado"); op: "rasgueado"; on: root.st.rasgueado }
                                        OpItem { text: i18n("Fade In"); op: "fadeIn"; on: root.st.fadeIn }
                                    }
                                    QQC2.MenuItem {
                                        text: root.st.instrChange >= 0 ? i18nc("@action", "Instrument Change: %1…", score.gmNames()[root.st.instrChange]) : i18nc("@action", "Instrument Change…")
                                        enabled: score.loaded && root.st.program >= 0
                                        onTriggered: instrDialog.open()
                                    }
                                    QQC2.MenuItem { action: beatTextAction }
                                    QQC2.Menu {
                                        title: i18nc("@title:menu", "Bar")
                                        QQC2.MenuItem { action: insertBarAction }
                                        QQC2.MenuItem { action: appendBarAction }
                                        QQC2.MenuItem { action: deleteBarAction }
                                        QQC2.MenuSeparator {}
                                        QQC2.MenuItem { action: markerAction }
                                        QQC2.MenuSeparator {}
                                        OpItem { text: i18n("Repeat Start"); op: "repeatOpen"; on: root.st.repeatOpen }
                                        OpItem { text: i18n("Repeat End"); op: "repeatClose"; on: root.st.repeatClose }
                                        OpItem { text: i18n("Double Bar Line"); op: "doubleBar"; on: root.st.doubleBar }
                                    }
                                }
                            }
                        }
                    }
                }

                Kirigami.Separator { Layout.fillWidth: true; visible: score.loaded }

                // Track panel: fixed left columns + one horizontally scrolling bar overview
                // (ruler, one tile row per track, marker row), all rows the same height.
                QQC2.ScrollView {
                    id: trackPanel
                    readonly property real rowH: Math.round(Kirigami.Units.gridUnit * 1.8)
                    readonly property real cell: Math.round(rowH * 0.8)
                    readonly property int bars: root.barInfo.count || 0
                    Layout.fillWidth: true
                    Layout.preferredHeight: Math.min(panelRow.implicitHeight, Kirigami.Units.gridUnit * 12)
                    visible: score.loaded
                    contentWidth: availableWidth
                    QQC2.ScrollBar.horizontal.policy: QQC2.ScrollBar.AlwaysOff

                    RowLayout {
                        id: panelRow
                        width: trackPanel.availableWidth
                        spacing: 0

                        // ---- left: track controls ----
                        ColumnLayout {
                            id: leftCol
                            spacing: 0
                            Layout.fillWidth: false
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 23
                            Layout.maximumWidth: Kirigami.Units.gridUnit * 23
                            Layout.alignment: Qt.AlignTop

                            RowLayout {
                                Layout.preferredHeight: trackPanel.rowH
                                spacing: 0
                                PanelButton { action: addTrackAction }
                                QQC2.Label { text: i18nc("@title track panel", "Tracks"); opacity: 0.7; Layout.preferredWidth: Kirigami.Units.gridUnit * 5 }
                                PanelButton { action: moveTrackUpAction }
                                PanelButton { action: moveTrackDownAction }
                                Item { Layout.fillWidth: true }
                                QQC2.Label { text: i18nc("@title column", "Volume"); opacity: 0.7; Layout.preferredWidth: Kirigami.Units.gridUnit * 5 }
                                QQC2.Label { text: i18nc("@title column", "Pan"); opacity: 0.7; Layout.preferredWidth: trackPanel.rowH + Kirigami.Units.smallSpacing }
                            }

                            Repeater {
                                model: root.trackInfo
                                delegate: QQC2.ItemDelegate {
                                    id: del
                                    required property int index
                                    required property var modelData
                                    Layout.fillWidth: true
                                    Layout.preferredHeight: trackPanel.rowH
                                    highlighted: index === score.track
                                    padding: 0
                                    leftPadding: 0
                                    onClicked: score.selectTrack(index)
                                    onDoubleClicked: { score.selectTrack(index); trackDialog.openEdit(index) }
                                    TapHandler {
                                        acceptedButtons: Qt.RightButton
                                        onTapped: { score.selectTrack(del.index); trackMenu.popup() }
                                    }
                                    QQC2.Menu {
                                        id: trackMenu
                                        QQC2.MenuItem { action: trackPropsAction }
                                        QQC2.MenuItem { action: renameTrackAction }
                                        QQC2.MenuItem { action: moveTrackUpAction }
                                        QQC2.MenuItem { action: moveTrackDownAction }
                                        QQC2.MenuItem { action: removeTrackAction }
                                    }
                                    contentItem: RowLayout {
                                        spacing: Kirigami.Units.smallSpacing
                                        Rectangle { Layout.preferredWidth: 4; Layout.fillHeight: true; color: root.trackColor(del.modelData.color) }
                                        QQC2.Label { text: del.modelData.icon; Layout.preferredWidth: Kirigami.Units.gridUnit * 1.2; horizontalAlignment: Text.AlignHCenter }
                                        QQC2.Label {
                                            Layout.fillWidth: true
                                            text: (del.index + 1) + ". " + del.modelData.name
                                            elide: Text.ElideRight
                                        }
                                        QQC2.ToolButton {
                                            // State shown by colour/opacity: the style's pressed look
                                            // is invisible on a selected (highlighted) row.
                                            icon.name: checked ? "audio-volume-muted" : "audio-volume-high"
                                            icon.color: checked ? Kirigami.Theme.negativeTextColor : (del.highlighted ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor)
                                            opacity: checked ? 1 : 0.45
                                            display: QQC2.AbstractButton.IconOnly
                                            checkable: true
                                            checked: del.modelData.mute
                                            focusPolicy: Qt.NoFocus
                                            onClicked: score.setMute(del.index, checked)
                                            QQC2.ToolTip.text: i18n("Mute")
                                            QQC2.ToolTip.visible: hovered
                                        }
                                        QQC2.ToolButton {
                                            icon.name: "audio-headphones"
                                            icon.color: checked ? Kirigami.Theme.neutralTextColor : (del.highlighted ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor)
                                            opacity: checked ? 1 : 0.45
                                            display: QQC2.AbstractButton.IconOnly
                                            checkable: true
                                            checked: del.modelData.solo
                                            focusPolicy: Qt.NoFocus
                                            onClicked: score.setSolo(del.index, checked)
                                            QQC2.ToolTip.text: i18n("Solo")
                                            QQC2.ToolTip.visible: hovered
                                        }
                                        QQC2.Slider {
                                            Layout.preferredWidth: Kirigami.Units.gridUnit * 5
                                            from: 0; to: 127; value: del.modelData.volume
                                            focusPolicy: Qt.NoFocus
                                            onMoved: score.setVolume(del.index, value)
                                            onPressedChanged: if (!pressed) score.commitMix()
                                            QQC2.ToolTip.text: i18n("Volume: %1", Math.round(value))
                                            QQC2.ToolTip.visible: hovered || pressed
                                        }
                                        QQC2.Dial {
                                            Layout.preferredWidth: trackPanel.rowH
                                            Layout.preferredHeight: trackPanel.rowH
                                            from: 0; to: 127; value: del.modelData.pan
                                            focusPolicy: Qt.NoFocus
                                            onMoved: score.setPan(del.index, value)
                                            onPressedChanged: if (!pressed) score.commitMix()
                                            QQC2.ToolTip.text: value < 62 ? i18n("Pan: %1 left", Math.round(64 - value))
                                                             : value > 66 ? i18n("Pan: %1 right", Math.round(value - 64))
                                                             : i18n("Pan: centre")
                                            QQC2.ToolTip.visible: hovered || pressed
                                        }
                                    }
                                }
                            }

                            // Master row
                            RowLayout {
                                Layout.preferredHeight: trackPanel.rowH
                                Layout.leftMargin: Kirigami.Units.smallSpacing
                                spacing: Kirigami.Units.smallSpacing
                                QQC2.Label { text: i18nc("@label master volume", "Master"); Layout.fillWidth: true; font.bold: true }
                                QQC2.Slider {
                                    Layout.preferredWidth: Kirigami.Units.gridUnit * 5
                                    from: 0; to: 100; value: score.masterVolume
                                    focusPolicy: Qt.NoFocus
                                    onMoved: score.setMasterVolume(Math.round(value))
                                    QQC2.ToolTip.text: i18n("Master volume: %1 %", Math.round(value))
                                    QQC2.ToolTip.visible: hovered || pressed
                                }
                                Item { Layout.preferredWidth: trackPanel.rowH }
                            }
                        }

                        Kirigami.Separator { Layout.fillHeight: true }

                        // ---- right: ruler, bar tiles, markers ----
                        Flickable {
                            id: barFlick
                            Layout.fillWidth: true
                            Layout.minimumWidth: Kirigami.Units.gridUnit * 6
                            Layout.preferredHeight: leftCol.implicitHeight + barScroll.height
                            Layout.alignment: Qt.AlignTop
                            contentWidth: trackPanel.bars * trackPanel.cell + Kirigami.Units.largeSpacing
                            contentHeight: height
                            flickableDirection: Flickable.HorizontalFlick
                            boundsBehavior: Flickable.StopAtBounds
                            clip: true
                            QQC2.ScrollBar.horizontal: QQC2.ScrollBar { id: barScroll }

                            // Keep the current bar in view.
                            Connections {
                                target: score
                                function onCurrentBarChanged() {
                                    const x = score.currentBar * trackPanel.cell
                                    if (x < barFlick.contentX || x + trackPanel.cell > barFlick.contentX + barFlick.width)
                                        barFlick.contentX = Math.max(0, Math.min(x - barFlick.width / 3, barFlick.contentWidth - barFlick.width))
                                }
                            }

                            Column {
                                // Ruler: 1, 4, 8, 12 …
                                Canvas {
                                    width: barFlick.contentWidth
                                    height: trackPanel.rowH
                                    property int n: trackPanel.bars
                                    property color fg: Kirigami.Theme.textColor
                                    onNChanged: requestPaint()
                                    onPaint: {
                                        const ctx = getContext("2d")
                                        ctx.reset()
                                        ctx.fillStyle = fg
                                        ctx.font = Math.round(trackPanel.rowH * 0.45) + "px sans-serif"
                                        for (let i = 0; i < n; i++) {
                                            if (i === 0 || (i + 1) % 4 === 0)
                                                ctx.fillText(String(i + 1), i * trackPanel.cell + 2, height * 0.7)
                                        }
                                    }
                                }
                                Repeater {
                                    model: root.trackInfo
                                    delegate: Canvas {
                                        id: tiles
                                        required property int index
                                        required property var modelData
                                        width: barFlick.contentWidth
                                        height: trackPanel.rowH
                                        property string bars: modelData.bars
                                        property int cur: score.currentBar
                                        property bool sel: index === score.track
                                        property color full: root.trackColor(modelData.color)
                                        property color empty: Qt.rgba(Kirigami.Theme.textColor.r, Kirigami.Theme.textColor.g, Kirigami.Theme.textColor.b, sel ? 0.16 : 0.07)
                                        property color mark: Kirigami.Theme.textColor
                                        onBarsChanged: requestPaint()
                                        onCurChanged: requestPaint()
                                        onSelChanged: requestPaint()
                                        onFullChanged: requestPaint()
                                        onPaint: {
                                            const ctx = getContext("2d")
                                            ctx.reset()
                                            const c = trackPanel.cell, pad = (height - c) / 2
                                            for (let i = 0; i < bars.length; i++) {
                                                ctx.fillStyle = bars[i] === "1" ? full : empty
                                                ctx.fillRect(i * c + 1, pad + 1, c - 2, c - 2)
                                                if (i === cur) {
                                                    ctx.strokeStyle = mark
                                                    ctx.lineWidth = 2
                                                    ctx.strokeRect(i * c + 2, pad + 2, c - 4, c - 4)
                                                }
                                            }
                                        }
                                        TapHandler {
                                            onTapped: (ev) => score.jumpTo(tiles.index, Math.floor(ev.position.x / trackPanel.cell))
                                        }
                                    }
                                }
                                // Section markers
                                Canvas {
                                    id: markerRow
                                    width: barFlick.contentWidth
                                    height: trackPanel.rowH
                                    property var markers: root.barInfo.markers || []
                                    property color fg: Kirigami.Theme.textColor
                                    onMarkersChanged: requestPaint()
                                    onPaint: {
                                        const ctx = getContext("2d")
                                        ctx.reset()
                                        ctx.fillStyle = fg
                                        ctx.font = Math.round(trackPanel.rowH * 0.42) + "px sans-serif"
                                        for (const m of markers) {
                                            const x = m[0] * trackPanel.cell + 3
                                            ctx.fillRect(x, 4, 2, height - 8)
                                            ctx.beginPath()
                                            ctx.moveTo(x + 2, 4); ctx.lineTo(x + 9, 7); ctx.lineTo(x + 2, 10)
                                            ctx.fill()
                                            if (m[1] !== "") ctx.fillText(m[1], x + 11, height * 0.62)
                                        }
                                    }
                                    // Click: go to the bar; double-click: edit its marker.
                                    TapHandler {
                                        onTapped: (ev) => score.jumpTo(score.track, Math.floor(ev.position.x / trackPanel.cell))
                                        onDoubleTapped: (ev) => { score.jumpTo(score.track, Math.floor(ev.position.x / trackPanel.cell)); markerDialog.open() }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        ColumnLayout {
            anchors.centerIn: parent
            width: Math.min(parent.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 30)
            visible: !score.loaded
            spacing: Kirigami.Units.largeSpacing

            Kirigami.PlaceholderMessage {
                Layout.fillWidth: true
                icon.name: "folder-music"
                text: i18n("Open a Guitar Pro file to get started")
                explanation: i18n("Plektrum plays and edits .gp3, .gp4 and .gp5 files.")
                helpfulAction: openAction
            }
            QQC2.Button { action: newAction; Layout.alignment: Qt.AlignHCenter }

            Kirigami.Heading {
                level: 4
                text: i18nc("@title", "Recent Files")
                visible: score.recent.length > 0
                Layout.topMargin: Kirigami.Units.largeSpacing
            }
            Repeater {
                model: score.recent
                delegate: QQC2.ItemDelegate {
                    required property string modelData
                    Layout.fillWidth: true
                    icon.name: "audio-x-generic"
                    text: modelData.split("/").pop()
                    onClicked: root.openRecent(modelData)
                    QQC2.ToolTip.text: modelData
                    QQC2.ToolTip.visible: hovered
                    QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                }
            }
        }
    }
}
