import React, { useMemo } from "react";
import type { SettingCategory, SettingDetail, SettingValue } from "../types";
import { CategoryIcon, SubcategoryIcon } from "./Icons";
import { SettingCard } from "./SettingCard";
import {
  buildSubcategoryCards,
  groupLevel3Sections,
  sectionKeyForSetting,
  subcategoryBlurb,
  subcategoryIconKey,
} from "../categoryNav";
import { tx, locSubcategoryName, locTitleById, locSectionTitle, isEnglishUi } from "../locale";

interface Props {
  category: SettingCategory;
  categoryTitle: string;
  settings: SettingDetail[];
  selectedSubcategory: string | null;
  showFlat: boolean;
  expandedSections: Record<string, boolean>;
  focusSettingId: string | null;
  compact?: boolean;
  onSelectSubcategory: (name: string | null) => void;
  onToggleFlat: (flat: boolean) => void;
  onToggleSection: (key: string, expanded: boolean) => void;
  onProposeChange: (settingId: string, value: SettingValue, simulateFailure?: boolean) => void;
  onOpenUri: (uri: string) => void;
  onToggleFavorite: (settingId: string) => void;
  onQuickApply?: (
    settingId: string,
    value: SettingValue,
    undoValue: SettingValue,
    successMessage: string
  ) => void;
  resolveStartupIcon?: (command: string) => Promise<string | null>;
}

export const CategoryBrowser: React.FC<Props> = ({
  category,
  categoryTitle,
  settings,
  selectedSubcategory,
  showFlat,
  expandedSections,
  focusSettingId,
  compact,
  onSelectSubcategory,
  onToggleFlat,
  onToggleSection,
  onProposeChange,
  onOpenUri,
  onToggleFavorite,
  onQuickApply,
  resolveStartupIcon,
}) => {
  const cards = useMemo(() => buildSubcategoryCards(settings), [settings]);
  const selectedItems = useMemo(() => {
    if (!selectedSubcategory) return [];
    return cards.find((c) => c.name === selectedSubcategory)?.items ?? [];
  }, [cards, selectedSubcategory]);
  const sections = useMemo(() => groupLevel3Sections(selectedItems), [selectedItems]);
  const focusedSection = focusSettingId ? sectionKeyForSetting(selectedItems, focusSettingId) : null;

  const renderCard = (detail: SettingDetail) => (
    <SettingCard
      key={detail.item.id}
      detail={detail}
      highlighted={focusSettingId === detail.item.id}
      onProposeChange={onProposeChange}
      onOpenUri={onOpenUri}
      onToggleFavorite={onToggleFavorite}
      onQuickApply={onQuickApply}
      resolveStartupIcon={resolveStartupIcon}
    />
  );

  if (showFlat) {
    return (
      <div className={compact ? "category-browser compact-pane" : "category-browser"}>
        <div className="settings-breadcrumb">
          <button type="button" className="breadcrumb-link" onClick={() => onToggleFlat(false)}>
            {categoryTitle}
          </button>
          <span className="breadcrumb-sep">›</span>
          <span className="breadcrumb-current">{tx("全部设置")}</span>
          <button type="button" className="btn btn-sm breadcrumb-action" onClick={() => onToggleFlat(false)}>
            {tx("返回分组")}</button>
        </div>
        {cards.length === 0 && (
          <div className="metric-card advanced-state">{tx("此分类下暂时没有可显示的设置项。")}</div>
        )}
        {cards.map((card) => (
          <section key={card.name} className="settings-subcategory">
            <header className="settings-subcategory-header">
              <h2>{locSubcategoryName(card.name)}</h2>
              <span className="settings-subcategory-count">{card.items.length}  {tx("项")}</span>
            </header>
            <div className="settings-subcategory-body">{card.items.map(renderCard)}</div>
          </section>
        ))}
      </div>
    );
  }

  if (!selectedSubcategory) {
    return (
      <div className={compact ? "category-browser compact-pane" : "category-browser"}>
        <div className="category-hub-toolbar">
          <div>
            <h2 className="category-hub-title">{categoryTitle}</h2>
            <p className="category-hub-sub">{tx("选择一个子分类查看设置，布局与 Windows 11 设置一致。")}</p>
          </div>
          <button type="button" className="btn btn-sm" onClick={() => onToggleFlat(true)}>
            {tx("展开全部平铺")}</button>
        </div>
        {cards.length === 0 && (
          <div className="metric-card advanced-state">{tx("此分类下暂时没有可显示的设置项。")}</div>
        )}
        <div className="subcategory-hub">
          {cards.map((card) => (
            <button
              key={card.name}
              type="button"
              className="subcategory-hub-card"
              onClick={() => onSelectSubcategory(card.name)}
            >
              <span className="subcategory-hub-icon">
                <SubcategoryIcon id={subcategoryIconKey(category, card.name)} size={20} />
              </span>
              <span className="subcategory-hub-text">
                <span className="subcategory-hub-name">{locSubcategoryName(card.name)}</span>
                <span className="subcategory-hub-examples">
                  {tx(subcategoryBlurb(card.name)) || card.examples.map((ex) => locTitleById(null, ex)).join(isEnglishUi() ? ", " : "、")}
                </span>
              </span>
              <span className="subcategory-hub-count">{card.items.length}  {tx("项")}</span>
              <span className="subcategory-hub-chevron" aria-hidden="true">›</span>
            </button>
          ))}
        </div>
      </div>
    );
  }

  const useExpanders = sections.length > 1;

  return (
    <div className={compact ? "category-browser compact-pane" : "category-browser"}>
      <div className="settings-breadcrumb">
        <button
          type="button"
          className="breadcrumb-back"
          aria-label={tx("返回子分类列表")}
          onClick={() => onSelectSubcategory(null)}
        >
          ←
        </button>
        <button type="button" className="breadcrumb-link" onClick={() => onSelectSubcategory(null)}>
          {categoryTitle}
        </button>
        <span className="breadcrumb-sep">›</span>
        <span className="breadcrumb-current">{locSubcategoryName(selectedSubcategory)}</span>
        <span className="settings-subcategory-count">{selectedItems.length}  {tx("项")}</span>
      </div>

      {selectedItems.length === 0 && (
        <div className="metric-card advanced-state">
          <div>{tx("此子分类下暂时没有可显示的设置项，可能在当前模式（标准模式）下被隐藏。")}</div>
          <button type="button" className="btn" onClick={() => onSelectSubcategory(null)}>
            {tx("返回子分类列表")}</button>
        </div>
      )}

      {!useExpanders && selectedItems.length > 0 && (
        <div className="settings-subcategory-body">{selectedItems.map(renderCard)}</div>
      )}

      {useExpanders &&
        sections.map((section, index) => {
          const stateKey = category + "::" + selectedSubcategory + "::" + section.key;
          const defaultOpen = index === 0 || focusedSection === section.key;
          const open = expandedSections[stateKey] ?? defaultOpen;
          const forcedOpen = focusedSection === section.key;
          const expanded = forcedOpen || open;
          return (
            <section key={section.key} className="level3-expander">
              <button
                type="button"
                className="level3-expander-header"
                aria-expanded={expanded}
                onClick={() => onToggleSection(stateKey, !expanded)}
              >
                <span className="level3-expander-title">{locSectionTitle(section.title)}</span>
                <span className="settings-subcategory-count">{section.items.length}  {tx("项")}</span>
                <span className={"level3-expander-chevron" + (expanded ? " open" : "")} aria-hidden="true">
                  ›
                </span>
              </button>
              {expanded && (
                <div className="settings-subcategory-body level3-expander-body">
                  {section.items.map(renderCard)}
                </div>
              )}
            </section>
          );
        })}
    </div>
  );
};
