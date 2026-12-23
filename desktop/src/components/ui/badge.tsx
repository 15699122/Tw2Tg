import type { HTMLAttributes, ReactElement } from "react";
import { cn } from "../../lib/utils.ts";

export type BadgeVariant =
  | "default"
  | "secondary"
  | "outline"
  | "success"
  | "warning"
  | "destructive";

const variants: Record<BadgeVariant, string> = {
  default: "ui-badge ui-badge-default",
  secondary: "ui-badge ui-badge-secondary",
  outline: "ui-badge ui-badge-outline",
  success: "ui-badge ui-badge-success",
  warning: "ui-badge ui-badge-warning",
  destructive: "ui-badge ui-badge-destructive",
};

export interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  variant?: BadgeVariant;
}

export function Badge({ className, variant = "default", ...props }: BadgeProps): ReactElement {
  return <span className={cn(variants[variant], className)} {...props} />;
}
