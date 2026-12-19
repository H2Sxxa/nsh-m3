import { signal, Text } from "nsh";
import { MaterialIcon, Sidebar, SidebarGroup, SidebarItem } from "nsh-m3";
import { Section } from "../shared";

export function SidebarPage() {
  const selected = signal("Starred");
  return (
    <Section title="Destinations and collapsible groups">
      <Sidebar style={{ width: "100%", maxWidth: 320, height: 320 }}
        header={<Text>Current destination: {selected()}</Text>}>
        <SidebarItem label="All files" icon={<MaterialIcon name="layers" />}
          selected={selected() === "All files"} onPress={() => selected.set("All files")} />
        <SidebarGroup label="Library" defaultExpanded>
          <SidebarItem label="Starred" icon={<MaterialIcon name="star" />}
            selected={selected() === "Starred"} onPress={() => selected.set("Starred")} />
          <SidebarItem label="Recent" icon={<MaterialIcon name="history" />}
            selected={selected() === "Recent"} onPress={() => selected.set("Recent")} />
          <SidebarItem label="Shared" disabled />
        </SidebarGroup>
      </Sidebar>
    </Section>
  );
}
