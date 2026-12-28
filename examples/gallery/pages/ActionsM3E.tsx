import { signal, Text, View } from "nsh";
import {
  Button, ButtonGroup, ButtonGroupItem, ExtendedFab, Fab, FabMenu, FabMenuItem,
  Icon, IconButton, M3, SplitButton, Toolbar,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function ButtonGroupPage() {
  const mode = signal("day");
  const fps = signal("60");
  const bold = signal(true);
  const italic = signal(false);
  const underline = signal(false);

  return (
    <Section
      title="ButtonGroup (Standard, Connected & Sizes)"
      code={() =>
        `<ButtonGroup variant="connected" size="extraSmall">\n  <ButtonGroupItem label="Day" selected={${mode() === "day"}} />\n  <ButtonGroupItem label="Week" selected={${mode() === "week"}} />\n  <ButtonGroupItem label="Month" selected={${mode() === "month"}} />\n</ButtonGroup>`
      }
    >
      <View style={{ gap: 14 }}>
        <ButtonGroup variant="connected">
          {["day", "week", "month"].map((id) => (
            <ButtonGroupItem
              label={id[0].toUpperCase() + id.slice(1)}
              selected={mode() === id}
              onPress={() => mode.set(id)}
            />
          ))}
        </ButtonGroup>
        <View style={{ ...row, gap: 12 }}>
          <ButtonGroup variant="connected" size="extraSmall">
            {["day", "week", "month"].map((id) => (
              <ButtonGroupItem
                label={id[0].toUpperCase() + id.slice(1)}
                selected={mode() === id}
                onPress={() => mode.set(id)}
              />
            ))}
          </ButtonGroup>
          <ButtonGroup variant="connected" size={28}>
            {["30", "60"].map((rate) => (
              <ButtonGroupItem
                label={`${rate} fps`}
                selected={fps() === rate}
                onPress={() => fps.set(rate)}
              />
            ))}
          </ButtonGroup>
        </View>
        <ButtonGroup variant="standard">
          <ButtonGroupItem
            label="Bold"
            selected={bold()}
            leadingIcon={<Icon source={outlined.FORMAT_BOLD} size={18} />}
            onPress={() => bold.set(!bold())}
          />
          <ButtonGroupItem
            label="Italic"
            selected={italic()}
            leadingIcon={<Icon source={outlined.FORMAT_ITALIC} size={18} />}
            onPress={() => italic.set(!italic())}
          />
          <ButtonGroupItem
            label="Underline"
            selected={underline()}
            leadingIcon={<Icon source={outlined.FORMAT_UNDERLINED} size={18} />}
            onPress={() => underline.set(!underline())}
          />
        </ButtonGroup>
      </View>
    </Section>
  );
}

export function SplitButtonPage() {
  const splitOpen = signal(false);
  const splitClicks = signal(0);

  return (
    <Section
      title="SplitButton"
      code={() =>
        `<SplitButton label="Publish" open={${splitOpen()}} onToggle={() => splitOpen.set(!splitOpen())} />`
      }
    >
      <View style={{ ...row, gap: 12 }}>
        <SplitButton
          label="Publish"
          variant="filled"
          open={splitOpen()}
          leadingIcon={<Icon source={outlined.SEND} size={18} />}
          onPress={() => splitClicks.set(splitClicks() + 1)}
          onToggle={() => splitOpen.set(!splitOpen())}
        />
        <SplitButton
          label="Export"
          variant="tonal"
          size="medium"
          open={splitOpen()}
          onPress={() => splitClicks.set(splitClicks() + 1)}
          onToggle={() => splitOpen.set(!splitOpen())}
        />
        <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
          {() => `Primary presses: ${splitClicks()}`}
        </Text>
      </View>
    </Section>
  );
}

export function FabPage() {
  const fabExpanded = signal(true);
  const fabMenuOpen = signal(false);
  const customFabMenuOpen = signal(false);

  return (
    <Section
      title="FAB, ExtendedFAB & FAB Menu"
      code={() =>
        `<Fab size="standard"><Icon source={outlined.ADD} /></Fab>\n<ExtendedFab label="Compose" expanded={${fabExpanded()}} />\n<FabMenu open={${fabMenuOpen()}}>...</FabMenu>`
      }
    >
      <View style={{ ...row, gap: 16, alignItems: "flex-end" }}>
        <Fab size="small" variant="surface" accessibilityLabel="Small FAB">
          <Icon source={outlined.EDIT} size={20} />
        </Fab>
        <Fab size="standard" variant="primary" accessibilityLabel="Standard FAB">
          <Icon source={outlined.ADD} size={24} />
        </Fab>
        <Fab size="medium" variant="tertiary" accessibilityLabel="Medium FAB">
          <Icon source={outlined.AUTO_AWESOME} size={28} />
        </Fab>
        <ExtendedFab
          label="Compose"
          expanded={fabExpanded()}
          icon={<Icon source={outlined.EDIT} size={22} />}
          onPress={() => fabExpanded.set(!fabExpanded())}
        />
        <FabMenu open={fabMenuOpen()} onToggle={({ open }) => fabMenuOpen.set(open)}>
          <FabMenuItem label="New Note" icon={<Icon source={outlined.NOTE_ADD} size={20} />} onPress={() => fabMenuOpen.set(false)} />
          <FabMenuItem label="Upload File" icon={<Icon source={outlined.UPLOAD_FILE} size={20} />} onPress={() => fabMenuOpen.set(false)} />
          <FabMenuItem label="Share Link" icon={<Icon source={outlined.SHARE} size={20} />} onPress={() => fabMenuOpen.set(false)} />
        </FabMenu>
        <FabMenu
          open={customFabMenuOpen()}
          variant="tertiary"
          icon={<Icon source={outlined.EDIT} size={24} />}
          onToggle={({ open }) => customFabMenuOpen.set(open)}
        >
          <FabMenuItem label="Draft" icon={<Icon source={outlined.EDIT} size={20} />} onPress={() => customFabMenuOpen.set(false)} />
          <FabMenuItem label="Palette" icon={<Icon source={outlined.PALETTE} size={20} />} onPress={() => customFabMenuOpen.set(false)} />
        </FabMenu>
      </View>
    </Section>
  );
}

export function ToolbarPage() {
  return (
    <Section
      title="Toolbar (Floating, Attached FAB & Docked)"
      code={`<Toolbar variant="floating" color="vibrant" fab={<Fab size="standard" variant="tertiary"><Icon source={outlined.ADD} /></Fab>}>...</Toolbar>\n<Toolbar variant="docked">...</Toolbar>`}
    >
      <View style={{ gap: 16, alignItems: "flex-start" }}>
        <Toolbar
          variant="floating"
          color="vibrant"
          fab={
            <Fab size="standard" variant="tertiary" accessibilityLabel="Create">
              <Icon source={outlined.ADD} size={24} />
            </Fab>
          }
        >
          <IconButton accessibilityLabel="Undo"><Icon source={outlined.UNDO} size={20} /></IconButton>
          <IconButton accessibilityLabel="Redo"><Icon source={outlined.REDO} size={20} /></IconButton>
          <IconButton accessibilityLabel="Crop"><Icon source={outlined.CROP} size={20} /></IconButton>
          <IconButton accessibilityLabel="Share"><Icon source={outlined.SHARE} size={20} /></IconButton>
        </Toolbar>
        <Toolbar variant="docked">
          <View style={{ ...row, gap: 4 }}>
            <IconButton accessibilityLabel="Home"><Icon source={outlined.HOME} size={20} /></IconButton>
            <IconButton accessibilityLabel="Search"><Icon source={outlined.SEARCH} size={20} /></IconButton>
            <IconButton accessibilityLabel="Library"><Icon source={outlined.BOOKMARKS} size={20} /></IconButton>
          </View>
          <Button label="Done" variant="filled" size="small" />
        </Toolbar>
      </View>
    </Section>
  );
}
