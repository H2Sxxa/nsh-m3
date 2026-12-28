import {
  colorScheme, computed, mount, openUrl, reduceMotion, Scroll, signal, Text, View,
  windowSize, type JSX, type ViewRef,
} from "nsh";
import { Window } from "nsh/desktop";
import {
  Icon, AppBar, Card, IconButton, M3, NavigationRail, SearchBar, Sidebar, SidebarGroup,
  SidebarItem, ThemeProvider, ThemeReveal, ThemeToggleButton, type ColorRole,
  type ComponentDefaults,
} from "nsh-m3";
import { outlined } from "../../src/icon/tsx";
import GoogleSansFlex from "./fonts/GoogleSansFlex.woff2";
import { ButtonGroupPage, FabPage, SplitButtonPage, ToolbarPage } from "./pages/ActionsM3E";
import { AppBarPage } from "./pages/AppBar";
import { ButtonPage } from "./pages/Button";
import { CardPage } from "./pages/Card";
import { ChipPage } from "./pages/Chip";
import { ColorsPage, galleryTheme } from "./pages/Colors";
import { CarouselPage, ListPage } from "./pages/Containment";
import { AvatarPage, BadgePage, SnackbarPage, TooltipPage } from "./pages/Feedback";
import { MotionPage, ShapesPage, TypographyPage } from "./pages/Foundations";
import { HomePage } from "./pages/Home";
import { IconButtonPage } from "./pages/IconButton";
import { LoadingIndicatorPage, RefreshIndicatorPage } from "./pages/LoadingIndicator";
import { MenuPage } from "./pages/Menu";
import { NavigationBarPage, NavigationRailPage, SearchPage, TabsPage } from "./pages/NavigationM3E";
import { DialogPage, SheetsPage } from "./pages/Overlays";
import { DatePickerPage, TimePickerPage } from "./pages/Pickers";
import { ProgressIndicatorPage } from "./pages/ProgressIndicator";
import { SelectionControlsPage } from "./pages/SelectionControls";
import { SidebarPage } from "./pages/Sidebar";
import { SliderPage } from "./pages/Slider";
import { TextFieldPage } from "./pages/TextField";
import { ThemeProviderPage } from "./pages/ThemeProvider";

const GITHUB_REPO = "https://github.com/H2Sxxa/nsh-m3";
const GITHUB_ICON =
  "data:image/svg+xml;utf8," +
  encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor">' +
      '<path d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844a9.59 9.59 0 0 1 2.504.337c1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.02 10.02 0 0 0 22 12.017C22 6.484 17.522 2 12 2Z"/>' +
      "</svg>",
  );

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
      title: "Actions",
      icon: outlined.TOUCH_APP,
      pages: [
        { title: "Button", icon: outlined.SMART_BUTTON, screen: ButtonPage },
        { title: "IconButton", icon: outlined.STAR, screen: IconButtonPage },
        { title: "ButtonGroup", icon: outlined.VIEW_WEEK, screen: ButtonGroupPage },
        { title: "SplitButton", icon: outlined.CALL_SPLIT, screen: SplitButtonPage },
        { title: "FAB & FAB Menu", icon: outlined.ADD_CIRCLE, screen: FabPage },
        { title: "Toolbar", icon: outlined.BUILD, screen: ToolbarPage },
      ],
    },
    {
      title: "Selection & Inputs",
      icon: outlined.CHECK_BOX,
      pages: [
        { title: "Switch, Checkbox & Radio", icon: outlined.TOGGLE_ON, screen: SelectionControlsPage },
        { title: "TextField", icon: outlined.TEXT_FIELDS, screen: TextFieldPage },
        { title: "Chip", icon: outlined.LABEL, screen: ChipPage },
        { title: "Slider", icon: outlined.TUNE, screen: SliderPage },
        { title: "Menu", icon: outlined.MORE_VERT, screen: MenuPage },
        { title: "DatePicker", icon: outlined.CALENDAR_MONTH, screen: DatePickerPage },
        { title: "TimePicker", icon: outlined.SCHEDULE, screen: TimePickerPage },
      ],
    },
    {
      title: "Communication",
      icon: outlined.NOTIFICATIONS,
      pages: [
        { title: "Badge", icon: outlined.MARK_CHAT_UNREAD, screen: BadgePage },
        { title: "Avatar", icon: outlined.PERSON, screen: AvatarPage },
        { title: "Tooltip", icon: outlined.INFO, screen: TooltipPage },
        { title: "Snackbar", icon: outlined.CHAT_BUBBLE, screen: SnackbarPage },
        { title: "Progress indicator", icon: outlined.PENDING, screen: ProgressIndicatorPage },
        { title: "Loading indicator", icon: outlined.ANIMATION, screen: LoadingIndicatorPage },
        { title: "Refresh indicator", icon: outlined.REFRESH, screen: RefreshIndicatorPage },
      ],
    },
    {
      title: "Containment",
      icon: outlined.DASHBOARD,
      pages: [
        { title: "Card", icon: outlined.CREDIT_CARD, screen: CardPage },
        { title: "List & Divider", icon: outlined.VIEW_LIST, screen: ListPage },
        { title: "Carousel", icon: outlined.VIEW_CAROUSEL, screen: CarouselPage },
        { title: "Dialog", icon: outlined.WEB_ASSET, screen: DialogPage },
        { title: "Sheets", icon: outlined.VERTICAL_SPLIT, screen: SheetsPage },
      ],
    },
    {
      title: "Navigation",
      icon: outlined.EXPLORE,
      pages: [
        { title: "AppBar & SearchAppBar", icon: outlined.WEB_ASSET, screen: AppBarPage },
        { title: "Tabs", icon: outlined.TAB, screen: TabsPage },
        { title: "NavigationBar", icon: outlined.DOCK_TO_BOTTOM, screen: NavigationBarPage },
        { title: "NavigationRail", icon: outlined.DOCK_TO_LEFT, screen: NavigationRailPage },
        { title: "Search", icon: outlined.SEARCH, screen: SearchPage },
        { title: "Sidebar", icon: outlined.VIEW_SIDEBAR, screen: SidebarPage },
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
        { title: "ThemeProvider", icon: outlined.LAYERS, screen: ThemeProviderPage },
      ],
    },
  ];
  function selectByTitle(title: string) {
    for (const group of groups) {
      const found = group.pages.find((p) => p.title === title);
      if (found) {
        select(found);
        return;
      }
    }
  }
  const homePage: Page = {
    title: "Home",
    icon: outlined.HOME,
    screen: () => (
      <HomePage
        groups={groups}
        compact={compact}
        onNavigate={selectByTitle}
        onOpenGithub={() => openUrl(GITHUB_REPO)}
      />
    ),
  };
  const current = signal<Page>(homePage);
  const navQuery = signal("");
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
      sidebar: { containerColor },
    };
  });
  function select(page: Page) {
    current.set(page);
    menu.set(false);
  }
  const trimmedQuery = computed(() => navQuery().trim().toLowerCase());
  const filteredGroups = computed(() => {
    const q = trimmedQuery();
    if (!q) return groups;
    return groups
      .map((group) => ({
        ...group,
        pages: group.pages.filter(
          (page) =>
            page.title.toLowerCase().includes(q) ||
            group.title.toLowerCase().includes(q),
        ),
      }))
      .filter((group) => group.pages.length > 0);
  });

  function NavigationItems() {
    return (
      <>
        <View style={{ paddingHorizontal: 8, paddingBottom: 8 }}>
          <SearchBar
            size="compact"
            value={navQuery()}
            placeholder="Filter components"
            onChange={({ value }) => navQuery.set(value)}
          />
        </View>
        <If when={!trimmedQuery()}>
          <SidebarItem
            label={homePage.title}
            icon={<Icon source={homePage.icon} />}
            selected={current() === homePage}
            onPress={() => select(homePage)}
          />
        </If>
        {filteredGroups().map((group) => (
          <SidebarGroup
            label={group.title}
            icon={<Icon source={group.icon} />}
            active={group.pages.includes(current())}
            defaultExpanded
          >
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
      </>
    );
  }
  function Navigation() {
    return (
      <Sidebar
        testID="gallery-sidebar"
        style={{ width: sidebarWidth(), height: "100%" }}
      >
        <NavigationItems />
      </Sidebar>
    );
  }

  return (
    <ThemeReveal>
      <ThemeProvider
        containerColor={shellSurface()}
        typography={M3.googleSansFlexTypography(GoogleSansFlex)}
        components={navigationTheme()}
        class="flex-1 flex-col"
      >
        <AppBar
          testID="gallery-appbar"
          title="NSH M3"
          class="pt-[env(safe-area-inset-top)] pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)]"
          navigation={
            <IconButton
              accessibilityLabel={navigationVisible() ? "Hide navigation" : "Open navigation"}
              onPress={toggleNavigation}
            >
              <Icon source={navigationVisible() ? outlined.LEFT_PANEL_CLOSE : outlined.MENU} />
            </IconButton>
          }
        >
          <IconButton
            accessibilityLabel="Open GitHub repository"
            onPress={() => openUrl(GITHUB_REPO)}
          >
            <Icon source={GITHUB_ICON} size={20} />
          </IconButton>
          <ThemeToggleButton />
        </AppBar>
        <View
          ref={body}
          class="flex-1 flex-row pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)] pb-[env(safe-area-inset-bottom)]"
          style={{ minHeight: 0, overflow: "hidden" }}
        >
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
                    <If when={current() !== homePage}>
                      <Text
                        style={{
                          ...M3.typography(wide() ? "displayMediumEmphasized" : "headlineMediumEmphasized"),
                          fontFamily: GoogleSansFlex,
                          fontVariationSettings: '"ROND" 100',
                        }}
                      >
                        {current().title}
                      </Text>
                    </If>
                    <Screen />
                  </View>
                </Scroll>
              );
            })()}
          </Card>
        </View>
        <If when={compact()}>
          <NavigationRail
            modal
            hideOnCollapse
            expanded={menu()}
            containerColor={shellSurface()}
            accessibilityLabel="Navigation"
            onDismiss={() => menu.set(false)}
            header={
              <IconButton accessibilityLabel="Close navigation" onPress={() => menu.set(false)}>
                <Icon source={outlined.CLOSE} />
              </IconButton>
            }
          >
            <NavigationItems />
          </NavigationRail>
        </If>
      </ThemeProvider>
    </ThemeReveal>
  );
}

mount(() => <Window id="main" title="NSH M3 Gallery">{Gallery}</Window>);
