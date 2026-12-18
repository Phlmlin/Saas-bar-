import type { ReactNode } from 'react';

import { AppShell } from './AppShell';

export default function AdminLayout({ children }: { children: ReactNode }) {
    return <AppShell admin>{children}</AppShell>;
}
