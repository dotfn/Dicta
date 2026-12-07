"use client";

import { useEffect, useRef } from "react";

interface SpatialStageProps {
  children: React.ReactNode;
  className?: string;
  maxTilt?: number;
  scrollTilt?: boolean;
  paused?: boolean;
}

/**
 * 3D perspective stage with spring-damped cursor tilt, specular light sheen,
 * and optional scroll-linked elevation. Eases cleanly to 0deg when paused (e.g. typing)
 * and flattens completely under prefers-reduced-motion.
 */
export function SpatialStage({
  children,
  className = "",
  maxTilt = 4.5,
  scrollTilt = false,
  paused = false,
}: SpatialStageProps) {
  const outerRef = useRef<HTMLDivElement>(null);
  const planeRef = useRef<HTMLDivElement>(null);
  const pausedRef = useRef(paused);
  pausedRef.current = paused;

  useEffect(() => {
    const outer = outerRef.current;
    const plane = planeRef.current;
    if (!outer || !plane) return;

    const mq = window.matchMedia("(prefers-reduced-motion: reduce)");
    if (mq.matches) {
      plane.style.transform = "";
      return;
    }

    let targetX = 0;
    let targetY = 0;
    let currentX = 0;
    let currentY = 0;
    let scrollTiltX = 0;
    let rafId = 0;
    let isHovered = false;

    const computeScrollTilt = () => {
      if (!scrollTilt) {
        scrollTiltX = 0;
        return;
      }
      const rect = outer.getBoundingClientRect();
      const vh = window.innerHeight || 900;
      const centerRatio = (rect.top + rect.height * 0.5 - vh * 0.5) / vh;
      const clamped = Math.max(-1, Math.min(1, centerRatio));
      scrollTiltX = Math.max(0, clamped) * 5;
    };

    const tick = () => {
      const effectiveTargetX = pausedRef.current ? 0 : targetX;
      const effectiveTargetY = pausedRef.current ? 0 : targetY;
      currentX += (effectiveTargetX - currentX) * 0.12;
      currentY += (effectiveTargetY - currentY) * 0.12;
      const rx = currentX + (isHovered || pausedRef.current ? 0 : scrollTiltX);
      const ry = currentY;
      const stillMoving =
        Math.abs(effectiveTargetX - currentX) > 0.015 ||
        Math.abs(effectiveTargetY - currentY) > 0.015;

      if (!stillMoving && !isHovered && Math.abs(rx) < 0.02 && Math.abs(ry) < 0.02) {
        // Clear 3D transform at rest so browsers exit the GPU raster layer and paint native Retina pixels
        plane.style.transform = "";
        rafId = 0;
        return;
      }

      plane.style.transform = `rotateX(${rx.toFixed(3)}deg) rotateY(${ry.toFixed(3)}deg)`;

      if (stillMoving || (isHovered && !pausedRef.current)) {
        rafId = window.requestAnimationFrame(tick);
      } else {
        rafId = 0;
      }
    };

    const kick = () => {
      if (!rafId) {
        rafId = window.requestAnimationFrame(tick);
      }
    };

    const onPointerMove = (event: PointerEvent) => {
      if (event.pointerType === "touch") return;
      if (pausedRef.current) {
        targetX = 0;
        targetY = 0;
        outer.style.setProperty("--glare-opacity", "0");
        kick();
        return;
      }
      const rect = outer.getBoundingClientRect();
      if (!rect.width || !rect.height) return;
      const nx = (event.clientX - rect.left) / rect.width;
      const ny = (event.clientY - rect.top) / rect.height;
      isHovered = true;
      targetY = (nx - 0.5) * 2 * maxTilt;
      targetX = (0.5 - ny) * 2 * maxTilt;
      outer.style.setProperty("--mx", `${(nx * 100).toFixed(1)}%`);
      outer.style.setProperty("--my", `${(ny * 100).toFixed(1)}%`);
      outer.style.setProperty("--glare-opacity", "1");
      kick();
    };

    const onPointerLeave = () => {
      isHovered = false;
      targetX = 0;
      targetY = 0;
      outer.style.setProperty("--glare-opacity", "0");
      kick();
    };

    const onScroll = () => {
      if (!scrollTilt || isHovered) return;
      computeScrollTilt();
      kick();
    };

    computeScrollTilt();
    kick();

    outer.addEventListener("pointermove", onPointerMove);
    outer.addEventListener("pointerleave", onPointerLeave);
    if (scrollTilt) {
      window.addEventListener("scroll", onScroll, { passive: true });
    }

    return () => {
      if (rafId) window.cancelAnimationFrame(rafId);
      outer.removeEventListener("pointermove", onPointerMove);
      outer.removeEventListener("pointerleave", onPointerLeave);
      if (scrollTilt) {
        window.removeEventListener("scroll", onScroll);
      }
    };
  }, [maxTilt, scrollTilt, paused]);

  return (
    <div ref={outerRef} className={`l-spatial ${className}`}>
      <div ref={planeRef} className="l-spatial__plane">
        {children}
      </div>
    </div>
  );
}
