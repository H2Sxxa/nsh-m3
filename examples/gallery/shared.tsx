import { Clipboard, colorScheme, signal, Text, View, windowSize, type JSX } from "nsh";
import { TextView } from "nsh/base";
import { Card, Icon, IconButton, M3 } from "nsh-m3";
import { outlined } from "../../src/icon/tsx";

export const row = { flexDirection: "row", flexWrap: "wrap", gap: 12, alignItems: "center" } as const;

export interface SectionProps {
  title: string;
  description?: string;
  code?: string | (() => string);
  language?: string;
  defaultCodeOpen?: boolean;
  children: JSX.Element;
}

export function Section(props: SectionProps) {
  const showCode = signal(props.defaultCodeOpen ?? true);
  const copied = signal(false);
  const hasCode = props.code !== undefined;

  const currentCode = () => {
    const raw = typeof props.code === "function" ? props.code() : (props.code ?? "");
    return raw.trim();
  };

  async function copyCode() {
    const text = currentCode();
    if (!text) return;
    await Clipboard.writeText(text);
    copied.set(true);
    setTimeout(() => copied.set(false), 1400);
  }

  return (
    <Card
      variant={colorScheme() === "light" ? "outlined" : "elevated"}
      elevation={0}
      shape="extraLarge"
      style={{ padding: windowSize().width < 680 ? 14 : 20, gap: 16 }}
    >
      <View style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 12 }}>
        <View style={{ flex: 1, minWidth: 0, gap: 2 }}>
          <Text style={M3.typography("titleMediumEmphasized")}>{props.title}</Text>
          {props.description && (
            <Text class="text-m3-on-surface-variant" style={M3.typography("bodySmall")}>
              {props.description}
            </Text>
          )}
        </View>
        {hasCode && (
          <View style={{ flexDirection: "row", alignItems: "center", gap: 4 }}>
            <IconButton
              size="extraSmall"
              variant="text"
              accessibilityLabel={copied() ? "Copied" : "Copy code"}
              onPress={copyCode}
            >
              <Icon source={copied() ? outlined.CHECK : outlined.CONTENT_COPY} size={18} />
            </IconButton>
            <IconButton
              size="extraSmall"
              variant={showCode() ? "tonal" : "text"}
              accessibilityLabel={showCode() ? "Hide code" : "Show code"}
              onPress={() => showCode.set(!showCode())}
            >
              <Icon source={outlined.CODE} size={18} />
            </IconButton>
          </View>
        )}
      </View>

      {props.children}

      {hasCode && (
        <If when={showCode()}>
          <TextView
            document={{
              blocks: [
                {
                  type: "codeBlock",
                  code: currentCode(),
                  language: props.language ?? "tsx",
                },
              ],
            }}
            selectable
            codeBlockLanguageLabel={false}
            classes={{
              codeBlock: "bg-m3-surface-container border border-m3-outline-variant/50 rounded-[14px]",
              codeBlockCode: "text-[13px] leading-[20px]",
            }}
          />
        </If>
      )}
    </Card>
  );
}
