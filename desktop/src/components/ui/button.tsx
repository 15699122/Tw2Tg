import type { ButtonHTMLAttributes, ReactElement } from "react";
import { cn } from "../../lib/utils.ts";

export type ButtonVariant = "default" | "secondary" | "ghost" | "destructive" | "outline";
export type ButtonSize = "unstyled" | "default" | "sm" | "lg" | "icon";

const variants: Record<ButtonVariant, string> = {
  default: "ui-button ui-button-default",
  secondary: "ui-button ui-button-secondary",
  ghost: "ui-button ui-button-ghost",
  destructive: "ui-button ui-button-destructive",
  outline: "ui-button ui-button-outline",
};

const sizes: Record<ButtonSize, string> = {
  unstyled: "",
  default: "ui-button-default-size",
  sm: "ui-button-sm",
  lg: "ui-button-lg",
  icon: "ui-button-icon",
};

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
}

export function Button({
  className,
  variant = "default",
  size = "default",
  ...props
}: ButtonProps): ReactElement {
  return <button className={cn(variants[variant], sizes[size], className)} {...props} />;
}
