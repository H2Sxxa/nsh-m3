import { signal, Text, View } from "nsh";
import { BottomSheet, Button, Dialog, Icon, M3, SideSheet } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function DialogPage() {
  const basicOpen = signal(false);
  const fullOpen = signal(false);

  return (
    <Section
      title="Dialog (Basic & Full-screen)"
      code={() =>
        `<Dialog open={${basicOpen()}} title="Discard draft?" actions={...}>...</Dialog>\n<Dialog variant="fullScreen" open={${fullOpen()}} title="New event">...</Dialog>`
      }
    >
      <View style={{ ...row, gap: 12 }}>
        <Button label="Open Basic Dialog" variant="tonal" onPress={() => basicOpen.set(true)} />
        <Button label="Open Full-screen Dialog" variant="outlined" onPress={() => fullOpen.set(true)} />
      </View>
      <Dialog
        open={basicOpen()}
        title="Discard draft?"
        icon={<Icon source={outlined.DELETE} size={24} />}
        actions={
          <>
            <Button label="Cancel" variant="text" onPress={() => basicOpen.set(false)} />
            <Button label="Discard" variant="filled" onPress={() => basicOpen.set(false)} />
          </>
        }
        onDismiss={() => basicOpen.set(false)}
      >
        <Text>Your unsaved changes will be permanently removed.</Text>
      </Dialog>
      <Dialog
        variant="fullScreen"
        open={fullOpen()}
        title="Create event"
        actions={<Button label="Save" variant="text" onPress={() => fullOpen.set(false)} />}
        onDismiss={() => fullOpen.set(false)}
      >
        <Text style={M3.typography("bodyLarge")}>
          Full-screen dialogs fill the viewport with a dedicated header bar and scrollable body.
        </Text>
      </Dialog>
    </Section>
  );
}

export function SheetsPage() {
  const bottomOpen = signal(false);
  const sideOpen = signal(false);
  const inlineSideOpen = signal(false);

  return (
    <Section
      title="BottomSheet & SideSheet"
      code={() =>
        `<BottomSheet open={${bottomOpen()}} title="Share link">...</BottomSheet>\n<SideSheet open={${sideOpen()}} title="Inspector">...</SideSheet>`
      }
    >
      <View style={{ ...row, gap: 12 }}>
        <Button label="Open Bottom Sheet" variant="tonal" onPress={() => bottomOpen.set(true)} />
        <Button label="Open Modal Side Sheet" variant="outlined" onPress={() => sideOpen.set(true)} />
        <Button
          label={inlineSideOpen() ? "Close Inline Side Sheet" : "Show Inline Side Sheet"}
          variant="outlined"
          onPress={() => inlineSideOpen.set(!inlineSideOpen())}
        />
      </View>
      <If when={inlineSideOpen()}>
        <View style={{ height: 220, flexDirection: "row", borderRadius: 12, overflow: "hidden" }}>
          <View style={{ flex: 1, padding: 16, justifyContent: "center" }}>
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
              Main canvas beside an inline standard SideSheet (0dp corners, 1dp leading divider).
            </Text>
          </View>
          <SideSheet
            open={inlineSideOpen()}
            modal={false}
            width={280}
            title="Details"
            onDismiss={() => inlineSideOpen.set(false)}
          >
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
              Inline standard side sheet coexists with main content without a dimmed scrim.
            </Text>
          </SideSheet>
        </View>
      </If>
      <BottomSheet open={bottomOpen()} title="Share document" onDismiss={() => bottomOpen.set(false)}>
        <View style={{ gap: 12 }}>
          <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
            Anyone with the link can view this Material 3 Expressive gallery.
          </Text>
          <Button label="Done" onPress={() => bottomOpen.set(false)} />
        </View>
      </BottomSheet>
      <SideSheet
        open={sideOpen()}
        title="Inspector"
        actions={<Button label="Apply" onPress={() => sideOpen.set(false)} />}
        onDismiss={() => sideOpen.set(false)}
      >
        <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
          Side sheets present supplementary details and filters without leaving the main canvas.
        </Text>
      </SideSheet>
    </Section>
  );
}
