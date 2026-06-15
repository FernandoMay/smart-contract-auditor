import React from 'react';
import { render, screen, fireEvent } from '@testing-library/react';
import '@testing-library/jest-dom';
import Home from '../app/page';

jest.mock('lucide-react', () => ({
  Shield: () => <svg data-testid="icon-shield" />,
  Upload: () => <svg data-testid="icon-upload" />,
  AlertTriangle: () => <svg data-testid="icon-alert" />,
  CheckCircle: () => <svg data-testid="icon-check" />,
  Search: () => <svg data-testid="icon-search" />,
}));

describe('Home Page', () => {
  it('renders the title', () => {
    render(<Home />);
    expect(screen.getByText('SmartAudit AI')).toBeInTheDocument();
  });

  it('renders the textarea for code input', () => {
    render(<Home />);
    const textarea = screen.getByPlaceholderText(/paste your smart contract code/i);
    expect(textarea).toBeInTheDocument();
  });

  it('disables button when no code is entered', () => {
    render(<Home />);
    const btn = screen.getByRole('button', { name: /start security audit/i });
    expect(btn).toBeDisabled();
  });

  it('enables button when code is entered', () => {
    render(<Home />);
    const textarea = screen.getByPlaceholderText(/paste your smart contract code/i);
    fireEvent.change(textarea, { target: { value: 'contract Test {}' } });
    const btn = screen.getByRole('button', { name: /start security audit/i });
    expect(btn).toBeEnabled();
  });

  it('shows analyzing state on click', () => {
    jest.useFakeTimers();
    render(<Home />);
    const textarea = screen.getByPlaceholderText(/paste your smart contract code/i);
    fireEvent.change(textarea, { target: { value: 'contract Test {}' } });
    fireEvent.click(screen.getByRole('button', { name: /start security audit/i }));
    expect(screen.getByText(/analyzing with ai/i)).toBeInTheDocument();
    jest.useRealTimers();
  });
});
