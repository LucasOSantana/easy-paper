import { ToggleSwitch } from "../../components/ToggleSwitch";
import { useI18n } from "../../../../i18n/I18nProvider";

interface AccentColorSectionProps {
  enabled: boolean;
  disabled: boolean;
  onChange: (enabled: boolean) => void;
}

export function AccentColorSection({ enabled, disabled, onChange }: AccentColorSectionProps) {
  const { m } = useI18n();
  const t = m.settings.appearance;

  return (
    <section className="feature-card">
      <div className="card-title-row card-title-row-flush">
        <div className="card-icon-badge">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M12 3a9 9 0 1 0 0 18c1.1 0 1.8-.9 1.8-1.8 0-.5-.2-.9-.5-1.2-.3-.3-.5-.7-.5-1.2 0-1 .8-1.8 1.8-1.8H17a4 4 0 0 0 4-4c0-4.4-4-8-9-8Z" />
            <circle cx="7.5" cy="11" r="1" />
            <circle cx="10.5" cy="7" r="1" />
            <circle cx="15" cy="7.5" r="1" />
          </svg>
        </div>
        <div className="card-headings">
          <h3 className="card-main-title">{t.accentTitle}</h3>
          <p className="card-description">{t.accentDescription}</p>
        </div>
        <ToggleSwitch
          checked={enabled}
          label={t.accentLabel}
          disabled={disabled}
          onChange={onChange}
        />
      </div>
    </section>
  );
}
