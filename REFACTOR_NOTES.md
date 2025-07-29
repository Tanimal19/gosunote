# Project Structure Documentation

## Overview
This project has been refactored to improve code organization, maintainability, and reusability while preserving all existing functionality and styles.

## Directory Structure

```
src/
├── lib/                          # Shared utilities and components
│   ├── components/               # Reusable UI components
│   │   ├── TitleBarButton.svelte # Generic title bar button component
│   │   └── index.ts              # Component exports
│   ├── icons/                    # SVG icon components
│   │   ├── PlusIcon.svelte       # Add button icon
│   │   ├── PinIcon.svelte        # Pin button icon
│   │   ├── EyeIcon.svelte        # Transparency toggle icon
│   │   ├── CloseIcon.svelte      # Close button icon
│   │   └── index.ts              # Icon exports
│   ├── constants.ts              # Application constants
│   ├── documentUtils.ts          # Document behavior utilities
│   ├── editorUtils.ts            # Milkdown editor configuration
│   ├── keyboardUtils.ts          # Keyboard shortcut handling
│   ├── styleConstants.ts         # Style-related constants
│   ├── windowUtils.ts            # Tauri window management
│   └── index.ts                  # Main library exports
└── routes/                       # SvelteKit routes
    ├── +layout.svelte            # App layout with TitleBar
    ├── +layout.ts                # Layout configuration
    ├── +page.svelte              # Main editor page
    └── TitleBar.svelte           # Window title bar component
```

## Key Improvements

### 1. **Separation of Concerns**
- **UI Components**: Extracted reusable `TitleBarButton` component
- **Business Logic**: Moved window operations to dedicated utilities
- **Configuration**: Centralized constants and configuration

### 2. **Reusable Components**
- **Icon Components**: SVG icons as individual Svelte components with configurable props
- **TitleBarButton**: Generic button component with consistent styling and behavior

### 3. **Utility Functions**
- **windowUtils.ts**: Centralized window management operations
- **keyboardUtils.ts**: Flexible keyboard shortcut system
- **editorUtils.ts**: Milkdown editor configuration
- **documentUtils.ts**: App-like document behavior

### 4. **Type Safety**
- Proper TypeScript interfaces for all utilities
- Type-safe keyboard shortcut configuration
- Strongly typed component props

### 5. **Clean Imports**
- Index files for cleaner import statements
- Logical grouping of related functionality
- Consistent export patterns

## Benefits

1. **Maintainability**: Clear separation makes the code easier to understand and modify
2. **Reusability**: Components and utilities can be easily reused across the application
3. **Testability**: Isolated utilities are easier to unit test
4. **Scalability**: Well-organized structure supports future feature additions
5. **Developer Experience**: Clean imports and consistent patterns improve DX

## Migration Notes

- All existing functionality has been preserved
- All styles remain exactly the same
- Keyboard shortcuts continue to work as before
- Window behavior is unchanged

The refactoring focused purely on code organization and maintainability without altering any user-facing features or visual appearance.
