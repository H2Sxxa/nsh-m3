import { signal, View } from "nsh";
import { Icon, TextField } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { Section } from "../shared";

export function TextFieldPage() {
  const name = signal("Ada Lovelace");
  const email = signal("ada@example.com");
  const password = signal("hunter2");
  const bio = signal("Building native apps with NSH M3.");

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
    </>
  );
}
