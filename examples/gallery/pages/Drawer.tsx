import { signal } from "nsh";
import { Icon, AppBar, Drawer, IconButton, Sidebar, SidebarItem } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { Section } from "../shared";

export function DrawerPage() {
  const open = signal(false);
  const folder = signal("Inbox");
  return (
    <Section
      title="Modal navigation"
      code={() =>
        `<Drawer open={${open()}} accessibilityLabel="Folders" onDismiss={() => open.set(false)}>\n  <Sidebar style={{ width: "100%", height: "100%" }}>\n    <SidebarItem label="${folder()}" selected onPress={() => open.set(false)} />\n  </Sidebar>\n</Drawer>`
      }
    >
      <AppBar
        title={folder()}
        navigation={
          <IconButton accessibilityLabel="Open folders" onPress={() => open.set(true)}>
            <Icon source={outlined.MENU} />
          </IconButton>
        }
      />
      <Drawer open={open()} accessibilityLabel="Folders" onDismiss={() => open.set(false)}>
        <Sidebar style={{ width: "100%", height: "100%" }}>
          {["Inbox", "Sent", "Archive"].map((label) => (
            <SidebarItem label={label} selected={folder() === label} onPress={() => {
              folder.set(label);
              open.set(false);
            }} />
          ))}
        </Sidebar>
      </Drawer>
    </Section>
  );
}
