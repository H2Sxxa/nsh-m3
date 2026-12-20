import {
  colorScheme, computed, mount, reduceMotion, Scroll, signal, Text, View,
  windowSize, type JSX, type ViewRef,
} from "nsh";
import { Window } from "nsh/desktop";
import {
  Icon, AppBar, Card, Drawer, IconButton, M3, Sidebar, SidebarGroup, SidebarItem, ThemeProvider,
  ThemeReveal, ThemeToggleButton, type ColorRole, type ComponentDefaults,
} from "nsh-m3";
import { outlined } from "../../src/icon/tsx";
import { AppBarPage } from "./pages/AppBar";
import { DrawerPage } from "./pages/Drawer";
import { ButtonPage } from "./pages/Button";
import { CardPage } from "./pages/Card";
import { ColorsPage, galleryTheme } from "./pages/Colors";
import { MotionPage, ShapesPage, TypographyPage } from "./pages/Foundations";
import { IconButtonPage } from "./pages/IconButton";
import { LoadingIndicatorPage } from "./pages/LoadingIndicator";
import { MenuPage } from "./pages/Menu";
import { ProgressIndicatorPage } from "./pages/ProgressIndicator";
import { SidebarPage } from "./pages/Sidebar";
import { ThemeProviderPage } from "./pages/ThemeProvider";

interface Page {
  title: string;
  icon: string;
  screen: () => JSX.Element;
}

interface Group {
  title: string;
  icon: string;
  pages: Page[];
}

function Gallery() {
  const theme = galleryTheme();
  const compact = computed(() => windowSize().width < 680);
  const wide = computed(() => windowSize().width >= 1100);
  const sidebarWidth = () => wide() ? 288 : 248;
  const inset = () => compact() ? 8 : 16;
  const groups: Group[] = [
    {
      title: "Components",
      icon: outlined.CATEGORY,
      pages: [
        { title: "Button", icon: outlined.SMART_BUTTON, screen: ButtonPage },
        { title: "IconButton", icon: outlined.STAR, screen: IconButtonPage },
        { title: "Card", icon: outlined.CREDIT_CARD, screen: CardPage },
        { title: "AppBar", icon: outlined.WEB_ASSET, screen: AppBarPage },
        { title: "Drawer", icon: outlined.SIDE_NAVIGATION, screen: DrawerPage },
        { title: "Sidebar", icon: outlined.VIEW_SIDEBAR, screen: SidebarPage },
        { title: "Loading indicator", icon: outlined.ANIMATION, screen: LoadingIndicatorPage },
        { title: "Progress indicator", icon: outlined.PENDING, screen: ProgressIndicatorPage },
        { title: "Menu", icon: outlined.MORE_VERT, screen: MenuPage },
        { title: "ThemeProvider", icon: outlined.LAYERS, screen: ThemeProviderPage },
      ],
    },
    {
      title: "Foundations",
      icon: outlined.DESIGN_SERVICES,
      pages: [
        { title: "Colors", icon: outlined.PALETTE, screen: () => <ColorsPage theme={theme} /> },
        { title: "Typography", icon: outlined.TITLE, screen: TypographyPage },
        { title: "Shapes", icon: outlined.ROUNDED_CORNER, screen: ShapesPage },
        { title: "Motion", icon: outlined.ANIMATION, screen: MotionPage },
      ],
    },
  ];
  const current = signal(groups[0].pages[0]);
  const menu = signal(false);
  const pinned = signal(true);
  const navigationVisible = () => compact() ? menu() : pinned();
  let body!: ViewRef;
  function toggleNavigation() {
    if (!compact() && !reduceMotion()) {
      const spring = M3.motion(pinned() ? "fastSpatial" : "defaultSpatial");
      body.animateLayout({ type: "spring", ...spring });
    }
    const visible = compact() ? menu : pinned;
    visible.set(!visible());
  }
  const dark = () => colorScheme() === "dark";
  const shellSurface = (): ColorRole => dark() ? "surfaceContainerLow" : "surfaceContainer";
  const navigationTheme = computed((): ComponentDefaults => {
    const containerColor = shellSurface();
    return {
      appBar: { containerColor },
      sidebar: { containerColor, expandedOpacity: dark() ? 0 : 0.10 },
      drawer: { containerColor },
    };
  });
  function select(page: Page) {
    current.set(page);
    menu.set(false);
  }
  function Navigation() {
    return (
      <Sidebar
        testID="gallery-sidebar"
        style={{ width: compact() ? "100%" : sidebarWidth(), height: "100%" }}
        header={compact() ? (
          <IconButton accessibilityLabel="Close navigation" onPress={() => menu.set(false)}>
            <Icon source={outlined.CLOSE} />
          </IconButton>
        ) : null}
      >
        {groups.map((group) => (
          <SidebarGroup label={group.title} icon={<Icon source={group.icon} />} defaultExpanded>
            {group.pages.map((page) => (
              <SidebarItem
                label={page.title}
                icon={<Icon source={page.icon} />}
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
    <ThemeReveal>
      <ThemeProvider
        containerColor={shellSurface()}
        components={navigationTheme()}
        class="flex-1 flex-col"
      >
        <AppBar
          testID="gallery-appbar"
          title="NSH M3"
          navigation={
            <IconButton
              accessibilityLabel={navigationVisible() ? "Hide navigation" : "Open navigation"}
              onPress={toggleNavigation}
            >
              <Icon source={navigationVisible() ? outlined.LEFT_PANEL_CLOSE : outlined.MENU} />
            </IconButton>
          }
        >
          <ThemeToggleButton />
        </AppBar>
        <View ref={body} class="flex-1 flex-row" style={{ minHeight: 0, overflow: "hidden" }}>
          <If when={!compact()}>
            <View
              style={{ marginLeft: pinned() ? 0 : -sidebarWidth(), pointerEvents: pinned() ? "auto" : "none" }}
              accessibilityElementsHidden={!pinned()}
            >
              <Navigation />
            </View>
          </If>
          <Card
            testID="gallery-panel"
            shape={compact() ? "extraLarge" : "extraLargeIncreased"}
            elevation={0}
            containerColor="surfaceContainerLowest"
            style={{
              flex: 1, minWidth: 0, overflow: "hidden",
              marginLeft: compact() || !pinned() ? inset() : 0,
              marginRight: inset(), marginBottom: inset(),
            }}
          >
            {(() => {
              const Screen = current().screen;
              return (
                <Scroll
                  style={{ flex: 1 }}
                  contentStyle={{ alignItems: "center", padding: compact() ? 16 : wide() ? 40 : 24 }}
                >
                  <View style={{ width: "100%", maxWidth: 1000, gap: wide() ? 24 : 16 }}>
                    <Text style={{ ...M3.typography(wide() ? "displayMedium" : "headlineMedium"), fontWeight: 600 }}>
                      {current().title}
                    </Text>
                    <Screen />
                  </View>
                </Scroll>
              );
            })()}
          </Card>
        </View>
        <If when={compact()}>
          <Drawer open={menu()} accessibilityLabel="Navigation" onDismiss={() => menu.set(false)}>
            <Navigation />
          </Drawer>
        </If>
      </ThemeProvider>
    </ThemeReveal>
  );
}

mount(() => <Window id="main" title="NSH M3 Gallery">{Gallery}</Window>);
