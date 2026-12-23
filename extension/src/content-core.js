// @ts-check
(function (global) {
  const dom = global.XArchiveDomExtractor || {};
  const graphql = global.XArchiveGraphqlParser || {};
  const ui = global.XArchiveButtonUi || {};

  global.XArchiveContent = {
    parseTweetId: dom.parseTweetId,
    parseTweetTarget: dom.parseTweetTarget,
    canonicalTweetUrl: dom.canonicalTweetUrl,
    primaryTweetLink: dom.primaryTweetLink,
    createStatusPoller: ui.createStatusPoller,
    replyLinkFor: dom.replyLinkFor,
    quoteLinkFor: dom.quoteLinkFor,
    articlesForMutation: dom.articlesForMutation,
    createStatusQueryBatches: ui.createStatusQueryBatches,
    archiveStatusToUiState: ui.archiveStatusToUiState,
    setArchiveButtonState: ui.setArchiveButtonState,
    applyArchiveStatus: ui.applyArchiveStatus,
    extractTweet: dom.extractTweet,
    findTweetArticles: dom.findTweetArticles,
    findMediaTileTargets: dom.findMediaTileTargets,
    createArchiveButton: ui.createArchiveButton,
    createMediaTileArchiveButton: ui.createMediaTileArchiveButton,
    installArchiveButtons: ui.installArchiveButtons,
    tweetIdToIsoTimestamp: dom.tweetIdToIsoTimestamp,
    extractAccountProfile: dom.extractAccountProfile,
    extractPageContext: dom.extractPageContext,
    setAccountBatchButtonState: ui.setAccountBatchButtonState,
    installAccountBatchButton: ui.installAccountBatchButton,
    startContentScript: ui.startContentScript,
    isDarkPageBackground: ui.isDarkPageBackground,
    parseGraphqlTimelineEntries: graphql.parseGraphqlTimelineEntries,
    evaluateDiscoveryStop: graphql.evaluateDiscoveryStop,
    extractDomTimelineCandidates: dom.extractDomTimelineCandidates,
  };
})(globalThis);
