import type { ReactNode } from "react";

export interface ToggleProps {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void | Promise<void>;
  children?: ReactNode;
  className?: string;
  disabled?: boolean;
  restoreFocusAfterBusy?: boolean;
  "aria-label"?: string;
}

export function Toggle(props: ToggleProps): import("react").ReactElement;
