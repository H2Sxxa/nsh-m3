import { signal, Text, View } from "nsh";
import {
  Button, Icon, IconButton, M3, Menu, MenuDivider, MenuItem,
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
    </>
  );
}
