import { signal, Text, View } from "nsh";
import { BottomSheet, Button, Dialog, Icon, M3, SideSheet } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function OverlaysPage() {
  const basicOpen = signal(false);
  const fullOpen = signal(false);
  const bottomOpen = signal(false);
  const sideOpen = signal(false);

  return (
    <>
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

      <Section
        title="BottomSheet & SideSheet"
        code={() =>
          `<BottomSheet open={${bottomOpen()}} title="Share link">...</BottomSheet>\n<SideSheet open={${sideOpen()}} title="Inspector">...</SideSheet>`
        }
      >
        <View style={{ ...row, gap: 12 }}>
          <Button label="Open Bottom Sheet" variant="tonal" onPress={() => bottomOpen.set(true)} />
          <Button label="Open Side Sheet" variant="outlined" onPress={() => sideOpen.set(true)} />
        </View>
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
    </>
  );
}
