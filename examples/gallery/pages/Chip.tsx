import { signal, View } from "nsh";
import { Chip, Icon } from "nsh-m3";
import { outlined } from "../../../src/icon/tsx";
import { row, Section } from "../shared";

export function ChipPage() {
  const filters = signal<string[]>(["rust", "m3e"]);
  const tags = signal<string[]>(["Native", "Expressive", "Spring"]);

  const toggleFilter = (id: string) => {
    const next = filters().includes(id) ? filters().filter((f) => f !== id) : [...filters(), id];
    filters.set(next);
  };

  return (
    <>
      <Section
        title="Filter chips"
        code={() =>
          `<Chip variant="filter" label="Rust" selected={${filters().includes("rust")}} />\n<Chip variant="filter" label="M3E" selected={${filters().includes("m3e")}} />`
        }
      >
        <View style={{ ...row, gap: 8 }}>
          {["rust", "m3e", "tsx", "spring"].map((id) => (
            <Chip
              variant="filter"
              label={id.toUpperCase()}
              selected={filters().includes(id)}
              onPress={() => toggleFilter(id)}
            />
          ))}
        </View>
      </Section>

      <Section
        title="Assist, Input & Suggestion chips"
        code={`<Chip variant="assist" label="Add to calendar" elevated />\n<Chip variant="input" label="Native" closeable />\n<Chip variant="suggestion" label="Show more" />`}
      >
        <View style={{ ...row, gap: 8 }}>
          <Chip
            variant="assist"
            label="Schedule"
            elevated
            leadingIcon={<Icon source={outlined.EVENT} size={18} />}
          />
          {tags().map((tag) => (
            <Chip
              variant="input"
              label={tag}
              closeable
              onClose={() => tags.set(tags().filter((t) => t !== tag))}
            />
          ))}
          <Chip variant="suggestion" label="Explore M3E" />
        </View>
      </Section>
    </>
  );
}
