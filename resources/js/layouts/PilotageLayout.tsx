import type { ReactNode } from 'react';

import { AppShell } from './AppShell';

export default function PilotageLayout({ children }: { children: ReactNode }) {
    return <AppShell>{children}</AppShell>;
}
