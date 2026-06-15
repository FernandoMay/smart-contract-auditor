import React from 'react';

const createMockIcon = (name: string) => {
  const Icon = (props: any) => React.createElement('svg', { 'data-testid': `icon-${name}`, ...props });
  Icon.displayName = name;
  return Icon;
};

export const Shield = createMockIcon('Shield');
export const Upload = createMockIcon('Upload');
export const AlertTriangle = createMockIcon('AlertTriangle');
export const CheckCircle = createMockIcon('CheckCircle');
export const Search = createMockIcon('Search');
