import { signal, View } from "nsh";
import {
  Avatar, Badge, Button, Icon, IconButton, Snackbar, SnackbarHost, Tooltip,
  type SnackbarHostRef, type SnackbarTone,
} from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function BadgePage() {
  const count = signal(7);
  const badgeHidden = signal(false);

  return (
    <Section
      title="Badge"
      code={() =>
        `<Badge count={${count()}} hidden={${badgeHidden()}}><IconButton ... /></Badge>\n<Badge><IconButton ... /></Badge>\n<Badge count={1200} maxCount={999} inline />`
      }
    >
      <View style={{ ...row, gap: 20 }}>
        <Badge>
          <IconButton accessibilityLabel="Notifications" variant="tonal">
            <Icon source={outlined.NOTIFICATIONS} size={20} />
          </IconButton>
        </Badge>
        <Badge count={count()} hidden={badgeHidden()}>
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
        <Button
          label={badgeHidden() ? "Show badge" : "Hide badge"}
          variant="outlined"
          size="extraSmall"
          onPress={() => badgeHidden.set(!badgeHidden())}
        />
      </View>
    </Section>
  );
}

export function AvatarPage() {
  return (
    <Section
      title="Avatar"
      code={`<Avatar name="Ada Lovelace" tone="primary" />\n<Avatar name="Grace Hopper" size="large" shape="large" tone="tertiary" />\n<Avatar fallback={<Icon source={outlined.PERSON} size={20} />} tone="surface" />`}
    >
      <View style={{ ...row, gap: 16 }}>
        <Avatar name="Ada Lovelace" size="extraSmall" tone="primary" />
        <Avatar name="Linus Torvalds" size="small" tone="secondary" />
        <Avatar name="Grace Hopper" size="medium" tone="tertiary" />
        <Badge count={3}>
          <Avatar name="Alan Turing" size="large" shape="large" tone="primary" />
        </Badge>
        <Avatar
          size="medium"
          tone="surface"
          accessibilityLabel="Guest user"
          fallback={<Icon source={outlined.PERSON} size={20} />}
        />
      </View>
    </Section>
  );
}

export function TooltipPage() {
  const clicked = signal(0);

  return (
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
          actions={
            <Button
              label={clicked() ? `Pressed (${clicked()})` : "Learn more"}
              variant="text"
              size="extraSmall"
              onPress={() => clicked.set(clicked() + 1)}
            />
          }
        >
          <Button label="Hover for rich tooltip" variant="tonal" />
        </Tooltip>
      </View>
    </Section>
  );
}

export function SnackbarPage() {
  const snackOpen = signal(false);
  const stacked = signal(true);
  let host!: SnackbarHostRef;

  function pushToast(tone: SnackbarTone, message: string, actionLabel?: string, stackedLayout = false) {
    host.show({
      tone,
      message,
      actionLabel,
      closeable: true,
      stacked: stackedLayout,
      durationMs: 4000,
    });
  }

  return (
    <Section
      title="Snackbar & SnackbarHost"
      code={() =>
        `<SnackbarHost ref={host} placement="bottomRight" maxVisible={${stacked() ? 3 : 1}} />\n// host.show({ tone: "tertiary", message: "Export complete", closeable: true })`
      }
    >
      <View style={{ ...row, gap: 10 }}>
        <Button label="Controlled snackbar" variant="outlined" size="small" onPress={() => snackOpen.set(true)} />
        <Button label="Inverse" variant="tonal" size="small" onPress={() => pushToast("inverse", "Draft archived to workspace", "Undo")} />
        <Button label="Primary" variant="tonal" size="small" onPress={() => pushToast("primary", "Syncing workspace metadata...")} />
        <Button label="Tertiary" variant="tonal" size="small" onPress={() => pushToast("tertiary", "Export completed successfully", "Open")} />
        <Button label="Error" variant="tonal" size="small" onPress={() => pushToast("error", "Failed to connect to kernel")} />
        <Button
          label="Stacked action"
          variant="tonal"
          size="small"
          onPress={() => pushToast("inverse", "Unable to sync offline edits to the workspace", "Retry sync", true)}
        />
        <Button
          label={stacked() ? "Mode: Stack (max 3)" : "Mode: M3 Queue (max 1)"}
          variant="text"
          size="small"
          onPress={() => stacked.set(!stacked())}
        />
        <Button label="Clear" variant="text" size="small" onPress={() => host.clear()} />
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
      <SnackbarHost
        ref={host}
        placement="bottomRight"
        maxVisible={stacked() ? 3 : 1}
      />
    </Section>
  );
}
