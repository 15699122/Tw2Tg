import type { HTMLAttributes, ReactElement } from "react";
import { cn } from "../../lib/utils.ts";

export function Separator({ className, ...props }: HTMLAttributes<HTMLDivElement>): ReactElement {
  return <div role="separator" className={cn("ui-separator", className)} {...props} />;
}
