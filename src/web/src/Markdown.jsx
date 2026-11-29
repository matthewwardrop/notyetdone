import React from 'react';

/**
 * Lightweight safe Markdown renderer for task descriptions.
 */
export function MarkdownRenderer({ content = '', className = '', onDoubleClick }) {
  if (!content || !content.trim()) {
    return (
      <div
        className={`markdown-empty ${className}`}
        onDoubleClick={onDoubleClick}
        title="Double click to edit description"
      >
        <span className="markdown-placeholder">
          No description provided. Double-click here to write details with Markdown.
        </span>
      </div>
    );
  }

  const elements = parseMarkdown(content);

  return (
    <div
      className={`markdown-body ${className}`}
      onDoubleClick={onDoubleClick}
      title="Double click to edit description"
    >
      {elements}
    </div>
  );
}

function parseMarkdown(text) {
  const lines = text.split(/\r?\n/);
  const nodes = [];
  let inCodeBlock = false;
  let codeBuffer = [];
  let codeLang = '';
  let inList = false;
  let listItems = [];
  let isNumberedList = false;

  const flushList = () => {
    if (inList && listItems.length > 0) {
      if (isNumberedList) {
        nodes.push(<ol key={`ol-${nodes.length}`}>{listItems}</ol>);
      } else {
        nodes.push(<ul key={`ul-${nodes.length}`}>{listItems}</ul>);
      }
      listItems = [];
      inList = false;
    }
  };

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];

    // Fenced code block toggle
    if (line.trim().startsWith('```')) {
      if (inCodeBlock) {
        nodes.push(
          <pre key={`code-${nodes.length}`} className="md-code-block">
            {codeLang && <div className="md-code-lang">{codeLang}</div>}
            <code>{codeBuffer.join('\n')}</code>
          </pre>
        );
        codeBuffer = [];
        codeLang = '';
        inCodeBlock = false;
      } else {
        flushList();
        inCodeBlock = true;
        codeLang = line.trim().slice(3).trim();
      }
      continue;
    }

    if (inCodeBlock) {
      codeBuffer.push(line);
      continue;
    }

    // Horizontal Rule
    if (/^(---|___|\*\*\*)\s*$/.test(line.trim())) {
      flushList();
      nodes.push(<hr key={`hr-${nodes.length}`} className="md-hr" />);
      continue;
    }

    // Headings (#, ##, ###)
    const headingMatch = line.match(/^(#{1,6})\s+(.*)$/);
    if (headingMatch) {
      flushList();
      const level = headingMatch[1].length;
      const headingText = headingMatch[2];
      const HeadingTag = `h${level}`;
      nodes.push(
        <HeadingTag key={`h-${nodes.length}`} className={`md-h md-h${level}`}>
          {renderInline(headingText)}
        </HeadingTag>
      );
      continue;
    }

    // Blockquote (> )
    if (line.trim().startsWith('>')) {
      flushList();
      const quoteText = line.replace(/^>\s?/, '');
      nodes.push(
        <blockquote key={`bq-${nodes.length}`} className="md-blockquote">
          {renderInline(quoteText)}
        </blockquote>
      );
      continue;
    }

    // Task List Checkbox (- [ ] or - [x])
    const taskMatch = line.match(/^(\s*)[-*]\s+\[([ xX])\]\s+(.*)$/);
    if (taskMatch) {
      inList = true;
      isNumberedList = false;
      const checked = taskMatch[2].toLowerCase() === 'x';
      const itemText = taskMatch[3];
      listItems.push(
        <li key={`task-${listItems.length}`} className="md-task-item">
          <input type="checkbox" readOnly checked={checked} className="md-task-checkbox" />
          <span className={checked ? 'md-task-done' : ''}>{renderInline(itemText)}</span>
        </li>
      );
      continue;
    }

    // Unordered List (- or *)
    const ulMatch = line.match(/^(\s*)[-*]\s+(.*)$/);
    if (ulMatch) {
      if (inList && isNumberedList) flushList();
      inList = true;
      isNumberedList = false;
      listItems.push(
        <li key={`li-${listItems.length}`}>{renderInline(ulMatch[2])}</li>
      );
      continue;
    }

    // Numbered List (1. )
    const olMatch = line.match(/^(\s*)\d+\.\s+(.*)$/);
    if (olMatch) {
      if (inList && !isNumberedList) flushList();
      inList = true;
      isNumberedList = true;
      listItems.push(
        <li key={`li-${listItems.length}`}>{renderInline(olMatch[2])}</li>
      );
      continue;
    }

    // Empty line separates blocks
    if (!line.trim()) {
      flushList();
      continue;
    }

    // Regular Paragraph
    flushList();
    nodes.push(
      <p key={`p-${nodes.length}`} className="md-p">
        {renderInline(line)}
      </p>
    );
  }

  if (inCodeBlock && codeBuffer.length > 0) {
    nodes.push(
      <pre key={`code-${nodes.length}`} className="md-code-block">
        <code>{codeBuffer.join('\n')}</code>
      </pre>
    );
  }

  flushList();
  return nodes;
}

function renderInline(text) {
  if (!text) return null;

  // Tokenize inline elements: bold (** or __), italic (* or _), strike (~~), inline code (`), links ([text](url))
  const parts = [];
  let remaining = text;
  let keyIdx = 0;

  while (remaining.length > 0) {
    // Inline code `...`
    const codeMatch = remaining.match(/^`([^`]+)`/);
    if (codeMatch) {
      parts.push(
        <code key={`c-${keyIdx++}`} className="md-inline-code">
          {codeMatch[1]}
        </code>
      );
      remaining = remaining.slice(codeMatch[0].length);
      continue;
    }

    // Link [label](url)
    const linkMatch = remaining.match(/^\[([^\]]+)\]\(([^)]+)\)/);
    if (linkMatch) {
      parts.push(
        <a
          key={`a-${keyIdx++}`}
          href={linkMatch[2]}
          target="_blank"
          rel="noopener noreferrer"
          className="md-link"
          onClick={(e) => e.stopPropagation()}
        >
          {linkMatch[1]}
        </a>
      );
      remaining = remaining.slice(linkMatch[0].length);
      continue;
    }

    // Angle bracket autolink <https://...> or <user@example.com>
    const autolinkMatch = remaining.match(/^<((?:https?:\/\/|[a-zA-Z0-9._%+-]+@)[^>]+)>/i);
    if (autolinkMatch) {
      const raw = autolinkMatch[1];
      const href = raw.includes('@') && !raw.startsWith('mailto:') ? `mailto:${raw}` : raw;
      parts.push(
        <a
          key={`auto-${keyIdx++}`}
          href={href}
          target="_blank"
          rel="noopener noreferrer"
          className="md-link"
          onClick={(e) => e.stopPropagation()}
        >
          {raw}
        </a>
      );
      remaining = remaining.slice(autolinkMatch[0].length);
      continue;
    }

    // Bare URL (https://..., http://..., www....)
    const bareUrlMatch = remaining.match(/^(https?:\/\/[^\s<>)\]}]+|www\.[^\s<>)\]}]+)/i);
    if (bareUrlMatch) {
      let rawUrl = bareUrlMatch[0];
      // Trim trailing punctuation that isn't part of the URL (e.g. ., ,, !, ?, ;, :)
      while (/[.,!?:;]$/.test(rawUrl)) {
        rawUrl = rawUrl.slice(0, -1);
      }
      // Balance trailing parentheses
      const openParens = (rawUrl.match(/\(/g) || []).length;
      let closeParens = (rawUrl.match(/\)/g) || []).length;
      while (closeParens > openParens && rawUrl.endsWith(')')) {
        rawUrl = rawUrl.slice(0, -1);
        closeParens--;
      }

      const href = rawUrl.toLowerCase().startsWith('www.') ? `https://${rawUrl}` : rawUrl;
      parts.push(
        <a
          key={`bare-url-${keyIdx++}`}
          href={href}
          target="_blank"
          rel="noopener noreferrer"
          className="md-link"
          onClick={(e) => e.stopPropagation()}
        >
          {rawUrl}
        </a>
      );
      remaining = remaining.slice(rawUrl.length);
      continue;
    }

    // Bare Email address (user@domain.com)
    const bareEmailMatch = remaining.match(/^([a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,})/);
    if (bareEmailMatch) {
      let rawEmail = bareEmailMatch[1];
      while (/[.,!?:;]$/.test(rawEmail)) {
        rawEmail = rawEmail.slice(0, -1);
      }
      parts.push(
        <a
          key={`bare-email-${keyIdx++}`}
          href={`mailto:${rawEmail}`}
          className="md-link"
          onClick={(e) => e.stopPropagation()}
        >
          {rawEmail}
        </a>
      );
      remaining = remaining.slice(rawEmail.length);
      continue;
    }

    // Bold **...** or __...__
    const boldMatch = remaining.match(/^(\*\*|__)(.*?)\1/);
    if (boldMatch) {
      parts.push(<strong key={`b-${keyIdx++}`}>{renderInline(boldMatch[2])}</strong>);
      remaining = remaining.slice(boldMatch[0].length);
      continue;
    }

    // Strikethrough ~~...~~
    const strikeMatch = remaining.match(/^~~(.*?)~~/);
    if (strikeMatch) {
      parts.push(<del key={`s-${keyIdx++}`}>{renderInline(strikeMatch[1])}</del>);
      remaining = remaining.slice(strikeMatch[0].length);
      continue;
    }

    // Italic *...* or _..._
    const italicMatch = remaining.match(/^(\*|_)(.*?)\1/);
    if (italicMatch) {
      parts.push(<em key={`i-${keyIdx++}`}>{renderInline(italicMatch[2])}</em>);
      remaining = remaining.slice(italicMatch[0].length);
      continue;
    }

    // Plain text up to next special char or link pattern
    const nextSpecial = remaining.search(/[`*_\\[~<]|https?:\/\/|\bwww\.|\b[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}/i);
    if (nextSpecial === -1) {
      parts.push(remaining);
      break;
    } else if (nextSpecial > 0) {
      parts.push(remaining.slice(0, nextSpecial));
      remaining = remaining.slice(nextSpecial);
    } else {
      // Current char was special but didn't match a token pattern, consume 1 char
      parts.push(remaining[0]);
      remaining = remaining.slice(1);
    }
  }

  return parts;
}
