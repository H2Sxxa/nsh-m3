import { signal, View } from "nsh";
import { Badge, Button, Icon, IconButton, Snackbar, Tooltip } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function FeedbackPage() {
  const count = signal(7);
  const snackOpen = signal(false);

  return (
    <>
      <Section
        title="Badge"
        code={() =>
          `<Badge count={${count()}}><IconButton ... /></Badge>\n<Badge><IconButton ... /></Badge>\n<Badge count={1200} maxCount={999} inline />`
        }
      >
        <View style={{ ...row, gap: 20 }}>
          <Badge>
            <IconButton accessibilityLabel="Notifications" variant="tonal">
              <Icon source={outlined.NOTIFICATIONS} size={20} />
            </IconButton>
          </Badge>
          <Badge count={count()}>
            <IconButton
              accessibilityLabel="Messages"
              variant="tonal"
              onPress={() => count.set(count() + 1)}
            >
              <Icon source={outlined.MAIL} size={20} />
            </IconButton>
          </Badge>
          <Badge count={1200} maxCount={999} inline />
          <Button label="Reset count" variant="outlined" size="extraSmall" onPress={() => count.set(1)} />
        </View>
      </Section>

      <Section
        title="Tooltip (Plain & Rich)"
        code={`<Tooltip text="Save changes"><IconButton ... /></Tooltip>\n<Tooltip title="Rich tooltip" text="Provides extra context and optional actions.">...</Tooltip>`}
      >
        <View style={{ ...row, gap: 16 }}>
          <Tooltip text="Save changes">
            <IconButton accessibilityLabel="Save" variant="outlined">
              <Icon source={outlined.SAVE} size={20} />
            </IconButton>
          </Tooltip>
          <Tooltip
            title="Material 3 Rich Tooltip"
            text="Rich tooltips display a subhead, multi-line body text, and optional actions."
            actions={<Button label="Learn more" variant="text" size="extraSmall" />}
          >
            <Button label="Hover for rich tooltip" variant="tonal" />
          </Tooltip>
        </View>
      </Section>

      <Section
        title="Snackbar"
        code={() =>
          `<Snackbar open={${snackOpen()}} message="Draft archived" actionLabel="Undo" closeable durationMs={4000} />`
        }
      >
        <View style={{ ...row, gap: 12 }}>
          <Button label="Show snackbar" onPress={() => snackOpen.set(true)} />
        </View>
        <Snackbar
          open={snackOpen()}
          message="Draft archived to workspace"
          actionLabel="Undo"
          closeable
          durationMs={4000}
          onAction={() => snackOpen.set(false)}
          onDismiss={() => snackOpen.set(false)}
        />
      </Section>
    </>
  );
}
