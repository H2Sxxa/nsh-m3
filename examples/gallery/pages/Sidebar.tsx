import { signal, Text } from "nsh";
import { Icon, Sidebar, SidebarGroup, SidebarItem } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { Section } from "../shared";

export function SidebarPage() {
  const selected = signal("Starred");
  return (
    <Section
      title="Destinations and collapsible groups"
      code={() =>
        `<Sidebar header={<Text>Current destination: ${selected()}</Text>}>\n  <SidebarItem label="All files" selected={${selected() === "All files"}} onPress={() => selected.set("All files")} />\n  <SidebarGroup label="Library" defaultExpanded>\n    <SidebarItem label="Starred" selected={${selected() === "Starred"}} onPress={() => selected.set("Starred")} />\n    <SidebarItem label="Recent" selected={${selected() === "Recent"}} onPress={() => selected.set("Recent")} />\n    <SidebarItem label="Shared" disabled />\n  </SidebarGroup>\n</Sidebar>`
      }
    >
      <Sidebar style={{ width: "100%", maxWidth: 320, height: 320 }}
        header={<Text>Current destination: {selected()}</Text>}>
        <SidebarItem label="All files" icon={<Icon source={outlined.LAYERS} />}
          selected={selected() === "All files"} onPress={() => selected.set("All files")} />
        <SidebarGroup label="Library" defaultExpanded>
          <SidebarItem label="Starred" icon={<Icon source={outlined.STAR} />}
            selected={selected() === "Starred"} onPress={() => selected.set("Starred")} />
          <SidebarItem label="Recent" icon={<Icon source={outlined.HISTORY} />}
            selected={selected() === "Recent"} onPress={() => selected.set("Recent")} />
          <SidebarItem label="Shared" disabled />
        </SidebarGroup>
      </Sidebar>
    </Section>
  );
}
