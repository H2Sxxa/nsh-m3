import { signal, View } from "nsh";
import { Combobox, Icon, Select, TextField } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { Section } from "../shared";

const REGION_OPTIONS = [
  { value: "us-west", label: "US West (Oregon)" },
  { value: "eu-central", label: "EU Central (Frankfurt)" },
  { value: "ap-northeast", label: "Asia Pacific (Tokyo)" },
  { value: "ap-southeast", label: "Asia Pacific (Singapore)", disabled: true },
];

export function TextFieldPage() {
  const name = signal("Ada Lovelace");
  const email = signal("ada@example.com");
  const password = signal("hunter2");
  const bio = signal("Building native apps with NSH M3.");
  const port = signal("8080");
  const filter = signal("");
  const region = signal("ap-northeast");
  const model = signal<string | null>("gemini-2.5-pro");

  const MODEL_OPTIONS = [
    { value: "gemini-2.5-pro", label: "Gemini 2.5 Pro" },
    { value: "gemini-2.5-flash", label: "Gemini 2.5 Flash" },
    { value: "claude-sonnet-4", label: "Claude Sonnet 4" },
    { value: "gpt-4o", label: "GPT-4o" },
    { value: "llama-4-maverick", label: "Llama 4 Maverick", disabled: true },
  ];

  return (
    <>
      <Section
        title="Filled & Outlined"
        code={() =>
          `<TextField variant="filled" label="Full name" value="${name()}" />\n<TextField variant="outlined" label="Email" value="${email()}" />`
        }
      >
        <View style={{ gap: 16, maxWidth: 420 }}>
          <TextField
            variant="filled"
            label="Full name"
            value={name()}
            leadingIcon={<Icon source={outlined.PERSON} size={20} />}
            supportingText="Shown on your public profile"
            onChange={({ value }) => name.set(value)}
          />
          <TextField
            variant="outlined"
            label="Email address"
            value={email()}
            keyboardType="email-address"
            autoCapitalize="none"
            autoCorrect={false}
            leadingIcon={<Icon source={outlined.MAIL} size={20} />}
            errorText={!email().includes("@") ? "Enter a valid email address" : undefined}
            onChange={({ value }) => email.set(value)}
          />
        </View>
      </Section>

      <Section
        title="Password, prefix/suffix & character counter"
        code={`<TextField variant="outlined" label="Password" masked />\n<TextField variant="filled" label="Bio" multiline maxLength={120} />`}
      >
        <View style={{ gap: 16, maxWidth: 420 }}>
          <TextField
            variant="outlined"
            label="Password"
            value={password()}
            masked
            leadingIcon={<Icon source={outlined.LOCK} size={20} />}
            onChange={({ value }) => password.set(value)}
          />
          <TextField
            variant="filled"
            label="Bio"
            value={bio()}
            multiline
            maxLength={120}
            supportingText="Tell others about yourself"
            onChange={({ value }) => bio.set(value)}
          />
        </View>
      </Section>

      <Section
        title="Compact & custom sizes"
        code={`<TextField variant="outlined" size="compact" placeholder="Port" value="8080" />\n<TextField variant="filled" size={32} placeholder="Filter items..." />`}
      >
        <View style={{ gap: 12, maxWidth: 420 }}>
          <TextField
            variant="outlined"
            size="compact"
            label="Port"
            value={port()}
            keyboardType="number-pad"
            returnKeyType="done"
            onChange={({ value }) => port.set(value)}
          />
          <TextField
            variant="filled"
            size={32}
            placeholder="Filter items..."
            value={filter()}
            returnKeyType="search"
            leadingIcon={<Icon source={outlined.SEARCH} size={16} />}
            onChange={({ value }) => filter.set(value)}
          />
        </View>
      </Section>

      <Section
        title="Select (Exposed Dropdown Menu)"
        code={() =>
          `<Select variant="outlined" label="Region" value="${region()}" options={...} />\n<Select variant="filled" size="compact" value="${region()}" options={...} />`
        }
      >
        <View style={{ gap: 12, maxWidth: 420 }}>
          <Select
            variant="outlined"
            label="Region"
            value={region()}
            options={REGION_OPTIONS}
            leadingIcon={<Icon source={outlined.PUBLIC} size={20} />}
            supportingText="Select your deployment region"
            onChange={({ value }) => region.set(value)}
          />
          <Select
            variant="filled"
            size="compact"
            placeholder="Choose region"
            value={region()}
            options={REGION_OPTIONS}
            onChange={({ value }) => region.set(value)}
          />
        </View>
      </Section>
      <Section
        title="Combobox (Searchable Exposed Dropdown)"
        code={() =>
          `<Combobox variant="outlined" label="Model" value={${JSON.stringify(model())}} options={...} />\n<Combobox variant="filled" size="compact" placeholder="Search model..." value={...} options={...} />`
        }
      >
        <View style={{ gap: 12, maxWidth: 420 }}>
          <Combobox
            variant="outlined"
            label="Model"
            placeholder="Type to filter models..."
            value={model()}
            options={MODEL_OPTIONS}
            leadingIcon={<Icon source={outlined.SEARCH} size={20} />}
            supportingText="Type to filter, press arrow keys to navigate, or click clear"
            onChange={({ value }) => model.set(value ?? null)}
          />
          <Combobox
            variant="filled"
            size="compact"
            placeholder="Search model..."
            value={model()}
            options={MODEL_OPTIONS}
            onChange={({ value }) => model.set(value ?? null)}
          />
        </View>
      </Section>
    </>
  );
}
