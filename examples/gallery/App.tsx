import {
  colorScheme, computed, Image, mount, Scroll, setColorScheme, signal, Text, View, windowSize, type JSX,
} from "nsh";
import { Window } from "nsh/desktop";
import { AppBar, Drawer, IconButton, M3, Sidebar, SidebarGroup, SidebarItem } from "nsh-m3";
import { AppBarPage } from "./pages/AppBar";
import { DrawerPage } from "./pages/Drawer";
import { ButtonPage } from "./pages/Button";
import { CardPage } from "./pages/Card";
import { ColorsPage, galleryTheme } from "./pages/Colors";
import { MotionPage, ShapesPage, TypographyPage } from "./pages/Foundations";
import { IconButtonPage } from "./pages/IconButton";
import { SidebarPage } from "./pages/Sidebar";
import { ThemeProviderPage } from "./pages/ThemeProvider";
import { icon, type IconName } from "./shared";

interface Page {
  title: string;
  icon: IconName;
  screen: () => JSX.Element;
}

interface Group {
  title: string;
  pages: Page[];
}

function Gallery() {
  const theme = galleryTheme();
  const groups: Group[] = [
    {
      title: "Components",
      pages: [
        { title: "Button", icon: "button", screen: ButtonPage },
        { title: "IconButton", icon: "icon", screen: IconButtonPage },
        { title: "Card", icon: "card", screen: CardPage },
        { title: "AppBar", icon: "menu", screen: AppBarPage },
        { title: "Drawer", icon: "sidebar", screen: DrawerPage },
        { title: "Sidebar", icon: "sidebar", screen: SidebarPage },
        { title: "ThemeProvider", icon: "layers", screen: ThemeProviderPage },
      ],
    },
    {
      title: "Foundations",
      pages: [
        { title: "Colors", icon: "palette", screen: () => <ColorsPage theme={theme} /> },
        { title: "Typography", icon: "type", screen: TypographyPage },
        { title: "Shapes", icon: "shape", screen: ShapesPage },
        { title: "Motion", icon: "motion", screen: MotionPage },
      ],
    },
  ];
  const current = signal(groups[0].pages[0]);
  const compact = computed(() => windowSize().width < 680);
  const menu = signal(false);
  const pinned = signal(true);
  const navigationVisible = () => compact() ? menu() : pinned();
  function toggleNavigation() {
    const visible = compact() ? menu : pinned;
    visible.set(!visible());
  }
  const dark = () => colorScheme() === "dark";
  function select(page: Page) {
    current.set(page);
    menu.set(false);
  }

  function Navigation() {
    return (
      <Sidebar
        style={{ width: compact() ? "100%" : 248, height: "100%" }}
        header={compact() ? (
          <IconButton accessibilityLabel="Close navigation" onPress={() => menu.set(false)}>
            <Image {...icon("close")} />
          </IconButton>
        ) : null}
      >
        {groups.map((group) => (
          <SidebarGroup label={group.title} defaultExpanded>
            {group.pages.map((page) => (
              <SidebarItem
                label={page.title}
                icon={<Image {...icon(page.icon)} />}
                selected={current() === page}
                onPress={() => select(page)}
              />
            ))}
          </SidebarGroup>
        ))}
      </Sidebar>
    );
  }

  return (
    <View class="flex-1 flex-col bg-m3-surface text-m3-on-surface">
      <AppBar
        title="NSH M3"
        navigation={
          <IconButton
            accessibilityLabel={navigationVisible() ? "Hide navigation" : "Open navigation"}
            onPress={toggleNavigation}
          >
            <Image {...icon("menu")} />
          </IconButton>
        }
      >
        <IconButton
          accessibilityLabel={dark() ? "Light theme" : "Dark theme"}
          variant="tonal"
          onPress={() => setColorScheme(dark() ? "light" : "dark")}
        >
          <Image {...icon(dark() ? "sun" : "moon")} />
        </IconButton>
      </AppBar>
      <View class="flex-1 flex-row" style={{ minHeight: 0 }}>
        <If when={!compact()}>
          <View style={{ display: pinned() ? "flex" : "none" }}>
            <Navigation />
          </View>
        </If>
        {(() => {
          const Screen = current().screen;
          return (
            <Scroll style={{ flex: 1, minWidth: 0 }} contentStyle={{ paddingHorizontal: compact() ? 16 : 28, paddingBottom: 36 }}>
              <View style={{ width: "100%", maxWidth: 1000, gap: 24, paddingTop: 8 }}>
                <Text style={M3.typography(compact() ? "headlineSmall" : "headlineMedium")}>{current().title}</Text>
                <Screen />
              </View>
            </Scroll>
          );
        })()}
      </View>
      <If when={compact()}>
        <Drawer open={menu()} accessibilityLabel="Navigation" onDismiss={() => menu.set(false)}>
          <Navigation />
        </Drawer>
      </If>
    </View>
  );
}

mount(() => <Window id="main" title="NSH M3 Gallery">{Gallery}</Window>);
