import { signal, Text, View } from "nsh";
import {
  Button, Icon, IconButton, List, ListItem, M3, NavigationBar, NavigationBarItem,
  NavigationRail, NavigationRailItem, NavigationRailSection, SearchBar, SearchView, Tab, Tabs,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function TabsPage() {
  const tab = signal(0);
  const scrollTab = signal(0);

  return (
    <Section
      title="Tabs (Primary, Secondary, Scrollable & Badges)"
      code={() =>
        `<Tabs variant="primary">\n  <Tab label="Overview" selected={${tab() === 0}} />\n  <Tab label="Inbox" badgeCount={5} selected={${tab() === 1}} />\n</Tabs>\n<Tabs scrollable variant="secondary">...</Tabs>`
      }
    >
      <View style={{ gap: 16 }}>
        <Tabs variant="primary">
          <Tab label="Overview" icon={<Icon source={outlined.HOME} size={24} />} selected={tab() === 0} onPress={() => tab.set(0)} />
          <Tab label="Specs" icon={<Icon source={outlined.TUNE} size={24} />} badgeCount={5} selected={tab() === 1} onPress={() => tab.set(1)} />
          <Tab label="Motion" icon={<Icon source={outlined.ANIMATION} size={24} />} badgeDot selected={tab() === 2} onPress={() => tab.set(2)} />
        </Tabs>
        <Tabs variant="secondary">
          <Tab label="All" selected={tab() === 0} onPress={() => tab.set(0)} />
          <Tab label="Active" badgeCount={12} selected={tab() === 1} onPress={() => tab.set(1)} />
          <Tab label="Archived" selected={tab() === 2} onPress={() => tab.set(2)} />
          <Tab label="Disabled" disabled />
        </Tabs>
        <Tabs scrollable variant="secondary">
          {["Overview", "Typography", "Color Roles", "Shapes", "Motion", "Elevation", "Accessibility"].map((name, i) => (
            <Tab label={name} selected={scrollTab() === i} onPress={() => scrollTab.set(i)} />
          ))}
        </Tabs>
      </View>
    </Section>
  );
}

export function NavigationBarPage() {
  const nav = signal(0);

  return (
    <Section
      title="NavigationBar (Vertical & M3E Horizontal)"
      code={`<NavigationBar layout="horizontal">\n  <NavigationBarItem label="Home" selected />\n  <NavigationBarItem label="Inbox" badgeCount={4} />\n</NavigationBar>`}
    >
      <View style={{ gap: 16 }}>
        <NavigationBar layout="vertical">
          <NavigationBarItem label="Home" icon={<Icon source={outlined.HOME} size={22} />} selected={nav() === 0} onPress={() => nav.set(0)} />
          <NavigationBarItem label="Inbox" icon={<Icon source={outlined.MAIL} size={22} />} badgeCount={4} selected={nav() === 1} onPress={() => nav.set(1)} />
          <NavigationBarItem label="Library" icon={<Icon source={outlined.BOOKMARKS} size={22} />} badgeDot selected={nav() === 2} onPress={() => nav.set(2)} />
        </NavigationBar>
        <NavigationBar layout="horizontal">
          <NavigationBarItem label="Home" icon={<Icon source={outlined.HOME} size={22} />} selected={nav() === 0} onPress={() => nav.set(0)} />
          <NavigationBarItem label="Inbox" icon={<Icon source={outlined.MAIL} size={22} />} badgeCount={4} selected={nav() === 1} onPress={() => nav.set(1)} />
          <NavigationBarItem label="Library" icon={<Icon source={outlined.BOOKMARKS} size={22} />} selected={nav() === 2} onPress={() => nav.set(2)} />
        </NavigationBar>
      </View>
    </Section>
  );
}

export function NavigationRailPage() {
  const nav = signal(0);
  const railExpanded = signal(false);
  const modalRailExpanded = signal(false);

  return (
    <Section
      title="NavigationRail (M3E Standard & Modal)"
      code={() =>
        `<NavigationRail expanded={${railExpanded()}}>\n  <NavigationRailSection label="Workspace" />\n  <NavigationRailItem label="Inbox" badgeCount={4} selected />\n</NavigationRail>\n<NavigationRail modal hideOnCollapse expanded={${modalRailExpanded()}} onDismiss={() => setOpen(false)}>...</NavigationRail>`
      }
    >
      <View style={{ ...row, alignItems: "stretch", gap: 16 }}>
        <NavigationRail
          expanded={railExpanded()}
          header={
            <IconButton accessibilityLabel="Toggle rail" onPress={() => railExpanded.set(!railExpanded())}>
              <Icon source={railExpanded() ? outlined.MENU_OPEN : outlined.MENU} size={22} />
            </IconButton>
          }
        >
          <NavigationRailItem label="Home" icon={<Icon source={outlined.HOME} size={22} />} selected={nav() === 0} onPress={() => nav.set(0)} />
          <NavigationRailItem label="Inbox" icon={<Icon source={outlined.MAIL} size={22} />} badgeCount={4} selected={nav() === 1} onPress={() => nav.set(1)} />
          <NavigationRailSection label="System" />
          <NavigationRailItem label="Settings" icon={<Icon source={outlined.SETTINGS} size={22} />} badgeDot selected={nav() === 2} onPress={() => nav.set(2)} />
        </NavigationRail>
        <View style={{ flex: 1, justifyContent: "center", gap: 12 }}>
          <Text class="text-m3-on-surface-variant" style={M3.typography("bodyMedium")}>
            Click the menu icon to animate between M3E collapsed (96dp) and expanded (240dp) states, with section headers and badges.
          </Text>
          <View style={{ flexDirection: "row" }}>
            <Button
              label="Open modal NavigationRail"
              variant="tonal"
              onPress={() => modalRailExpanded.set(true)}
            />
          </View>
        </View>
      </View>
      <NavigationRail
        modal
        hideOnCollapse
        expanded={modalRailExpanded()}
        accessibilityLabel="Modal navigation rail"
        onDismiss={() => modalRailExpanded.set(false)}
        header={
          <IconButton accessibilityLabel="Close navigation rail" onPress={() => modalRailExpanded.set(false)}>
            <Icon source={outlined.MENU_OPEN} size={22} />
          </IconButton>
        }
      >
        <NavigationRailSection label="Main" />
        <NavigationRailItem label="Home" icon={<Icon source={outlined.HOME} size={22} />} selected={nav() === 0} onPress={() => { nav.set(0); modalRailExpanded.set(false); }} />
        <NavigationRailItem label="Inbox" icon={<Icon source={outlined.MAIL} size={22} />} badgeCount={4} selected={nav() === 1} onPress={() => { nav.set(1); modalRailExpanded.set(false); }} />
        <NavigationRailSection label="System" />
        <NavigationRailItem label="Settings" icon={<Icon source={outlined.SETTINGS} size={22} />} badgeDot selected={nav() === 2} onPress={() => { nav.set(2); modalRailExpanded.set(false); }} />
      </NavigationRail>
    </Section>
  );
}

export function SearchPage() {
  const query = signal("");
  const searchOpen = signal(false);
  const fullSearchOpen = signal(false);

  return (
    <Section
      title="SearchBar & SearchView"
      code={() => `<SearchBar value="${query()}" placeholder="Search components" />\n<SearchBar size="compact" value="${query()}" placeholder="Compact sidebar search" />`}
    >
      <View style={{ gap: 12, maxWidth: 480 }}>
        <SearchBar
          value={query()}
          placeholder="Search Material 3 components"
          onChange={({ value }) => query.set(value)}
        />
        <SearchBar
          size="compact"
          value={query()}
          placeholder="Compact sidebar search (36dp)"
          onChange={({ value }) => query.set(value)}
        />
        <View style={{ ...row, gap: 10 }}>
          <Button label="Open Docked SearchView" variant="tonal" onPress={() => searchOpen.set(true)} />
          <Button label="Open FullScreen SearchView" variant="outlined" onPress={() => fullSearchOpen.set(true)} />
        </View>
      </View>
      <SearchView
        open={searchOpen()}
        value={query()}
        placeholder="Search anything..."
        onChange={({ value }) => query.set(value)}
        onDismiss={() => searchOpen.set(false)}
      >
        <List>
          <ListItem headline="ButtonGroup" supportingText="M3E connected action groups" onPress={() => searchOpen.set(false)} />
          <ListItem headline="SplitButton" supportingText="Primary action with trailing menu" onPress={() => searchOpen.set(false)} />
          <ListItem headline="DatePicker" supportingText="Single date and range selection" onPress={() => searchOpen.set(false)} />
        </List>
      </SearchView>
      <SearchView
        variant="fullScreen"
        open={fullSearchOpen()}
        value={query()}
        placeholder="Full-screen mobile search..."
        trailing={
          <IconButton accessibilityLabel="Voice search">
            <Icon source={outlined.MIC} size={22} />
          </IconButton>
        }
        onChange={({ value }) => query.set(value)}
        onDismiss={() => fullSearchOpen.set(false)}
      >
        <List variant="segmented">
          <ListItem headline="SearchAppBar" supportingText="M3E embedded search top app bar" onPress={() => fullSearchOpen.set(false)} />
          <ListItem headline="Carousel" supportingText="Multi-browse, Hero, CenterAlignedHero" onPress={() => fullSearchOpen.set(false)} />
        </List>
      </SearchView>
    </Section>
  );
}
