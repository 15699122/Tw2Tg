import { useEffect, useRef } from "react";
import type { ReactElement, ReactNode } from "react";

export interface ToggleProps {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void | Promise<void>;
  children?: ReactNode;
  className?: string;
  disabled?: boolean;
  restoreFocusAfterBusy?: boolean;
  "aria-label"?: string;
}

/** A labelled boolean control; never submits its containing form. */
export function Toggle({
  checked,
  onCheckedChange,
  children,
  className = "",
  disabled = false,
  restoreFocusAfterBusy = false,
  "aria-label": ariaLabel,
}: ToggleProps): ReactElement {
  const inputRef = useRef<HTMLInputElement | null>(null);
  const restoreFocus = useRef(false);
  useEffect(() => {
    if (!disabled && restoreFocus.current) {
      if (document.activeElement === document.body) inputRef.current?.focus();
      restoreFocus.current = false;
    }
  }, [disabled]);
  const change = (value: boolean) => {
    if (restoreFocusAfterBusy && document.activeElement === inputRef.current) restoreFocus.current = true;
    void onCheckedChange(value);
  };
  return (
    <label className={`ui-toggle-field ${className}`}>
      <input
        ref={inputRef}
        className="ui-toggle-input"
        type="checkbox"
        role="switch"
        aria-label={ariaLabel}
        checked={checked}
        disabled={disabled}
        onChange={(event) => change(event.target.checked)}
        onKeyDown={(event) => {
          if (event.key !== "Enter") return;
          event.preventDefault();
          if (!disabled && !event.repeat) change(!checked);
        }}
      />
      <span>{children}</span>
    </label>
  );
}
