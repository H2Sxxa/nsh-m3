import { Image, signal } from "nsh";
import { AppBar, IconButton } from "nsh-m3";
import { icon, Section } from "../shared";

export function AppBarPage() {
  const starred = signal(false);
  return (
    <Section title="Title and actions">
      <AppBar title={starred() ? "Starred" : "All files"}>
        <IconButton
          accessibilityLabel="Toggle starred files"
          variant={starred() ? "tonal" : "text"}
          onPress={() => starred.set(!starred())}
        >
          <Image {...icon("icon")} />
        </IconButton>
      </AppBar>
    </Section>
  );
}
