import type { ButtonHTMLAttributes } from "react";

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "default" | "secondary" | "ghost" | "destructive" | "outline";
  size?: "unstyled" | "default" | "sm" | "lg" | "icon";
}

export function Button(props: ButtonProps): import("react").ReactElement;
