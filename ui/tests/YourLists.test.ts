import { render, screen, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it } from 'vitest';
import YourLists from '../src/lib/components/YourLists.svelte';
import { m } from '../src/lib/paraglide/messages.js';
import { YOUR_LISTS_STORAGE_KEY } from '../src/lib/your-lists';
import { rememberedLists } from './builders';
import { denyLocalStorage } from './helpers';

const SHOWN = 3;

const heading = () => screen.queryByRole('heading', { name: m.your_lists_heading() });

beforeEach(() => localStorage.clear());

describe('YourLists', () => {
  it('is hidden when no list is remembered (FR-027)', () => {
    render(YourLists);
    expect(heading()).toBeNull();
    expect(screen.queryByRole('list')).toBeNull();
  });

  it('is hidden when the browser does not allow storage (FR-029)', () => {
    denyLocalStorage();
    render(YourLists);
    expect(heading()).toBeNull();
  });

  it('is hidden when the stored value is invalid', () => {
    localStorage.setItem(YOUR_LISTS_STORAGE_KEY, '{not json');
    render(YourLists);
    expect(heading()).toBeNull();
  });

  it('shows the remembered lists newest first, each linking to its page (FR-026)', () => {
    const entries = rememberedLists(SHOWN);
    localStorage.setItem(YOUR_LISTS_STORAGE_KEY, JSON.stringify(entries));
    render(YourLists);
    expect(heading()).toBeTruthy();
    const section = screen.getByRole('region', { name: m.your_lists_heading() });
    const links = within(section).getAllByRole('link');
    expect(links.map((link) => link.textContent)).toEqual(entries.map((entry) => entry.title));
    expect(links.map((link) => link.getAttribute('href'))).toEqual(
      entries.map((entry) => `/lists/${entry.id}`),
    );
  });
});
