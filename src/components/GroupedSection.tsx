import { ReactNode } from "react";

interface Props {
  title: string;
  footer?: string;
  children: ReactNode;
}

export function GroupedSection({ title, footer, children }: Props) {
  return (
    <section className="group">
      <h2 className="group-title">{title}</h2>
      <div className="group-content">{children}</div>
      {footer && <p className="group-footer">{footer}</p>}
    </section>
  );
}
