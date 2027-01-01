import { signal, Text, View } from "nsh";
import { BottomSheet, Button, Dialog, Icon, List, ListItem, M3, SideSheet } from "nsh-m3";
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

const queue = [
  ["Morning Tide", "3:42"],
  ["Long Exposure", "4:10"],
  ["Glasshouse", "2:58"],
  ["Changing Lines", "3:18"],
  ["Daybreak Ferry", "4:21"],
  ["In Transit", "3:37"],
  ["High Windows", "3:52"],
  ["Lighthouse Walk", "4:16"],
  ["Northbound", "2:48"],
  ["Silver Coast", "3:28"],
  ["Late Train", "4:02"],
  ["Tidal Pool", "2:54"],
  ["Waterline", "3:04"],
  ["Small Hours", "3:55"],
  ["Distant Stations", "4:23"],
  ["Night Crossing", "3:36"],
  ["Under the Pier", "4:08"],
  ["First Light", "3:40"],
] as const;

export function SheetsPage() {
  const bottomOpen = signal(false);
  const queueOpen = signal(false);
  const detent = signal(0);
  const sideOpen = signal(false);
  const inlineSideOpen = signal(false);

  return (
    <Section
      title="BottomSheet & SideSheet"
      code={() =>
        `<BottomSheet open={${bottomOpen()}} title="Share document">...</BottomSheet>
<BottomSheet
  open={${queueOpen()}}
  detents={[{ fraction: 0.4 }, { fraction: 0.72 }, "fullscreen"]}
  initialDetent={0}
  onDetentChange={({ index }) => detent.set(index)}
  onDismiss={() => queueOpen.set(false)}
>
  <Queue />
</BottomSheet>
<SideSheet open={${sideOpen()}} title="Inspector">...</SideSheet>`
      }
    >
      <View style={{ ...row, gap: 12 }}>
        <Button label="Open Bottom Sheet" variant="tonal" onPress={() => bottomOpen.set(true)} />
        <Button
          label="Open Queue"
          leadingIcon={<Icon source={outlined.QUEUE_MUSIC} size={18} />}
          onPress={() => {
            detent.set(0);
            queueOpen.set(true);
          }}
        />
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
      <BottomSheet
        open={queueOpen()}
        title="Now playing"
        detents={[{ fraction: 0.4 }, { fraction: 0.72 }, "fullscreen"]}
        initialDetent={0}
        onDetentChange={({ index }) => detent.set(index)}
        onDismiss={() => queueOpen.set(false)}
      >
        <View style={{ gap: 16 }}>
          <View class="bg-m3-primary-container" style={{ ...row, padding: 20, borderRadius: 24 }}>
            <Icon source={outlined.GRAPHIC_EQ} size={36} color="onPrimaryContainer" />
            <View style={{ flex: 1 }}>
              <Text class="text-m3-on-primary-container" style={M3.typography("titleLarge")}>Harbor Lights</Text>
              <Text class="text-m3-on-primary-container" style={M3.typography("bodyMedium")}>The Soundings</Text>
            </View>
            <Text class="text-m3-on-primary-container" style={M3.typography("labelLarge")}>
              {() => ["40%", "72%", "Fullscreen"][detent()]}
            </Text>
          </View>
          <Text style={M3.typography("titleMedium")}>Up next</Text>
          <List variant="segmented">
            {queue.map(([title, duration]) => (
              <ListItem
                headline={title}
                interactive={false}
                leading={<Icon source={outlined.MUSIC_NOTE} size={20} />}
                trailing={<Text style={M3.typography("bodyMedium")}>{duration}</Text>}
              />
            ))}
          </List>
          <Button label="Close queue" variant="tonal" onPress={() => queueOpen.set(false)} />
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
