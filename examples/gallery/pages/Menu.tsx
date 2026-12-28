import { signal, Text, View } from "nsh";
import {
  Button, Icon, IconButton, M3, Menu, MenuDivider, MenuGroup, MenuItem,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function MenuPage() {
  const lastAction = signal("None");
  const showLineNumbers = signal(true);
  const wordWrap = signal(false);
  const sortOrder = signal<"name" | "date" | "size">("name");

  return (
    <>
      <Section
        title="Basic & destructive actions"
        code={() =>
          `<Menu trigger={<Button label="Open menu" variant="tonal" />}>\n  <MenuItem label="Cut" leadingIcon={<Icon source={outlined.CONTENT_CUT} size={20} />} trailingText="Ctrl+X" onSelect={() => {}} />\n  <MenuItem label="Copy" leadingIcon={<Icon source={outlined.CONTENT_COPY} size={20} />} trailingText="Ctrl+C" onSelect={() => {}} />\n  <MenuDivider />\n  <MenuItem label="Delete" leadingIcon={<Icon source={outlined.DELETE} size={20} />} destructive onSelect={() => {}} />\n</Menu>\n// Last selected: ${lastAction()}`
        }
      >
        <View style={{ ...row, gap: 16 }}>
          <Menu
            trigger={<Button label="Open menu" variant="tonal" />}
          >
            <MenuItem
              label="Cut"
              leadingIcon={<Icon source={outlined.CONTENT_CUT} size={20} />}
              trailingText="Ctrl+X"
              onSelect={() => lastAction.set("Cut")}
            />
            <MenuItem
              label="Copy"
              leadingIcon={<Icon source={outlined.CONTENT_COPY} size={20} />}
              trailingText="Ctrl+C"
              onSelect={() => lastAction.set("Copy")}
            />
            <MenuItem
              label="Paste"
              leadingIcon={<Icon source={outlined.CONTENT_PASTE} size={20} />}
              trailingText="Ctrl+V"
              disabled
            />
            <MenuDivider />
            <MenuItem
              label="Delete"
              leadingIcon={<Icon source={outlined.DELETE} size={20} />}
              destructive
              onSelect={() => lastAction.set("Delete")}
            />
          </Menu>

          <Menu
            placement="bottom"
            align="end"
            trigger={
              <IconButton variant="outlined" accessibilityLabel="More options">
                <Icon source={outlined.MORE_VERT} size={20} />
              </IconButton>
            }
          >
            <MenuItem
              label="Edit"
              leadingIcon={<Icon source={outlined.EDIT} size={20} />}
              onSelect={() => lastAction.set("Edit")}
            />
            <MenuItem
              label="Share"
              leadingIcon={<Icon source={outlined.SHARE} size={20} />}
              onSelect={() => lastAction.set("Share")}
            />
            <MenuDivider />
            <MenuItem
              label="Archive"
              leadingIcon={<Icon source={outlined.ARCHIVE} size={20} />}
              onSelect={() => lastAction.set("Archive")}
            />
          </Menu>

          <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
            {() => `Last selected: ${lastAction()}`}
          </Text>
        </View>
      </Section>

      <Section
        title="Checkable & radio items"
        code={() =>
          `<Menu trigger={<Button label="View options" variant="outlined" />}>\n  <MenuItem label="Line numbers" checked={${showLineNumbers()}} closeOnSelect={false} onSelect={() => {}} />\n  <MenuItem label="Word wrap" checked={${wordWrap()}} closeOnSelect={false} onSelect={() => {}} />\n  <MenuDivider />\n  <MenuItem label="Sort by ${sortOrder()}" role="menuitemradio" checked onSelect={() => {}} />\n</Menu>`
        }
      >
        <View style={{ ...row, gap: 16 }}>
          <Menu trigger={<Button label="View options" variant="outlined" />}>
            <MenuItem
              label="Line numbers"
              checked={showLineNumbers()}
              closeOnSelect={false}
              leadingIcon={<Icon source={showLineNumbers() ? outlined.CHECK : outlined.FORMAT_LIST_NUMBERED} size={20} />}
              onSelect={() => showLineNumbers.set(!showLineNumbers())}
            />
            <MenuItem
              label="Word wrap"
              checked={wordWrap()}
              closeOnSelect={false}
              leadingIcon={<Icon source={wordWrap() ? outlined.CHECK : outlined.WRAP_TEXT} size={20} />}
              onSelect={() => wordWrap.set(!wordWrap())}
            />
            <MenuDivider />
            {(["name", "date", "size"] as const).map((mode) => (
              <MenuItem
                label={`Sort by ${mode}`}
                role="menuitemradio"
                checked={sortOrder() === mode}
                leadingIcon={sortOrder() === mode ? <Icon source={outlined.CHECK} size={20} /> : undefined}
                onSelect={() => sortOrder.set(mode)}
              />
            ))}
          </Menu>

          <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
            {() => `Sort: ${sortOrder()} · Lines: ${showLineNumbers() ? "on" : "off"} · Wrap: ${wordWrap() ? "on" : "off"}`}
          </Text>
        </View>
      </Section>

      <Section
        title="M3E Vibrant & Gap-Grouped Menus"
        code={`<Menu color="vibrant" grouped trigger={<Button label="Vibrant grouped" variant="filled" />}>\n  <MenuGroup>\n    <MenuItem label="Duplicate" />\n    <MenuItem label="Move to folder" />\n  </MenuGroup>\n  <MenuGroup>\n    <MenuItem label="Delete" destructive />\n  </MenuGroup>\n</Menu>`}
      >
        <View style={{ ...row, gap: 16 }}>
          <Menu
            color="vibrant"
            trigger={<Button label="Vibrant menu" variant="filled" />}
          >
            <MenuItem
              label="Star item"
              checked={showLineNumbers()}
              closeOnSelect={false}
              leadingIcon={<Icon source={outlined.STAR} size={20} />}
              onSelect={() => {
                showLineNumbers.set(!showLineNumbers());
                lastAction.set("Vibrant: Star");
              }}
            />
            <MenuItem
              label="Share link"
              leadingIcon={<Icon source={outlined.SHARE} size={20} />}
              onSelect={() => lastAction.set("Vibrant: Share")}
            />
          </Menu>

          <Menu
            grouped
            trigger={<Button label="Grouped menu" variant="tonal" />}
          >
            <MenuGroup>
              <MenuItem
                label="Edit"
                leadingIcon={<Icon source={outlined.EDIT} size={20} />}
                onSelect={() => lastAction.set("Group 1: Edit")}
              />
              <MenuItem
                label="Duplicate"
                leadingIcon={<Icon source={outlined.CONTENT_COPY} size={20} />}
                onSelect={() => lastAction.set("Group 1: Duplicate")}
              />
            </MenuGroup>
            <MenuGroup>
              <MenuItem
                label="Archive"
                leadingIcon={<Icon source={outlined.ARCHIVE} size={20} />}
                onSelect={() => lastAction.set("Group 2: Archive")}
              />
              <MenuItem
                label="Delete"
                leadingIcon={<Icon source={outlined.DELETE} size={20} />}
                destructive
                onSelect={() => lastAction.set("Group 2: Delete")}
              />
            </MenuGroup>
          </Menu>

          <Menu
            color="vibrant"
            grouped
            trigger={<Button label="Vibrant + Grouped" variant="outlined" />}
          >
            <MenuGroup>
              <MenuItem
                label="Sort by name"
                checked={sortOrder() === "name"}
                onSelect={() => sortOrder.set("name")}
              />
              <MenuItem
                label="Sort by date"
                checked={sortOrder() === "date"}
                onSelect={() => sortOrder.set("date")}
              />
            </MenuGroup>
            <MenuGroup>
              <MenuItem
                label="Reset filters"
                leadingIcon={<Icon source={outlined.REFRESH} size={20} />}
                onSelect={() => lastAction.set("Reset filters")}
              />
            </MenuGroup>
          </Menu>
        </View>
      </Section>
    </>
  );
}
