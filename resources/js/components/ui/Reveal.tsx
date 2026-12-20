import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';

/**
 * Gently reveals a block when it enters the viewport. Honors `prefers-reduced-motion` via CSS
 * and immediately marks elements visible if `IntersectionObserver` is unavailable.
 */
export function Reveal({
    children,
    className,
    delayMs = 0,
}: {
    children: ReactNode;
    className?: string;
    delayMs?: number;
}) {
    const ref = useRef<HTMLDivElement>(null);
    const [visible, setVisible] = useState(() => typeof window === 'undefined' || !('IntersectionObserver' in window));

    useEffect(() => {
        const node = ref.current;
        if (!node || visible) {
            return;
        }
        const observer = new IntersectionObserver(
            (entries) => {
                if (entries.some((entry) => entry.isIntersecting)) {
                    setVisible(true);
                    observer.disconnect();
                }
            },
            { threshold: 0.12, rootMargin: '0px 0px -24px 0px' },
        );
        observer.observe(node);
        return () => observer.disconnect();
    }, [visible]);

    return (
        <div
            ref={ref}
            data-visible={visible ? 'true' : 'false'}
            style={delayMs > 0 ? { transitionDelay: `${delayMs}ms` } : undefined}
            className={`reveal-item ${className ?? ''}`}
        >
            {children}
        </div>
    );
}
