import React, { useState, useEffect, useRef } from 'react';

/**
 * Shared presentation component for all dialogs / modals.
 * Provides consistent backdrop, escape key dismissal, outside click handling,
 * and smooth fade-in / fade-out animations.
 */
export function Modal({
  isOpen,
  onClose,
  children,
  className = '',
  overlayClassName = '',
  contentStyle = {},
  overlayStyle = {},
  closeOnEsc = true,
  closeOnOverlayClick = true,
  zIndex,
}) {
  const [isRendered, setIsRendered] = useState(Boolean(isOpen));
  const [isClosing, setIsClosing] = useState(false);
  const closingTimerRef = useRef(null);
  const lastChildrenRef = useRef(children);

  if (isOpen && children) {
    lastChildrenRef.current = children;
  }

  useEffect(() => {
    if (isOpen) {
      if (closingTimerRef.current) {
        clearTimeout(closingTimerRef.current);
        closingTimerRef.current = null;
      }
      setIsRendered(true);
      setIsClosing(false);
    } else if (isRendered && !isClosing) {
      setIsClosing(true);
      if (closingTimerRef.current) clearTimeout(closingTimerRef.current);
      closingTimerRef.current = setTimeout(() => {
        setIsRendered(false);
        setIsClosing(false);
        closingTimerRef.current = null;
      }, 150);
    }
  }, [isOpen, isRendered, isClosing]);

  useEffect(() => {
    return () => {
      if (closingTimerRef.current) clearTimeout(closingTimerRef.current);
    };
  }, []);

  useEffect(() => {
    if (!isRendered || !closeOnEsc) return;
    const handleKeyDown = (e) => {
      if (e.key === 'Escape') {
        onClose?.();
      }
    };
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [isRendered, closeOnEsc, onClose]);

  if (!isRendered) return null;

  const combinedOverlayStyle = {
    ...overlayStyle,
    ...(zIndex ? { zIndex } : {}),
  };

  return (
    <div
      className={`modal-overlay ${isClosing ? 'modal-closing' : ''} ${overlayClassName}`.trim()}
      style={combinedOverlayStyle}
      onClick={closeOnOverlayClick ? onClose : undefined}
    >
      <div
        className={`modal-content ${isClosing ? 'modal-closing' : ''} ${className}`.trim()}
        style={contentStyle}
        onClick={(e) => e.stopPropagation()}
      >
        {isOpen ? children : (lastChildrenRef.current || children)}
      </div>
    </div>
  );
}
