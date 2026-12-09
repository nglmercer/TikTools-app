// THIS FILE IS GENERATED. Run bun scripts/task.ts contracts.

export const EVENT_REGISTRY_VERSION = 9 as const;

const USER_SAMPLE = {
  "avatarUrl": "sample",
  "isModerator": false,
  "isSubscriber": false,
  "nickname": "Viewer Demo",
  "secUid": "",
  "uniqueId": "usuario_demo",
  "userId": "1"
} as const;

const ENVELOPE_FIELDS = [
  {
    "path": "event.user.avatarUrl",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Avatar Url",
      "i18key": "automation.event.field.event.user.avatarUrl.label"
    },
    "hint": {
      "default": "AutomationUser.avatarUrl",
      "i18key": "automation.event.field.event.user.avatarUrl.hint"
    }
  },
  {
    "path": "event.user.isModerator",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Is Moderator",
      "i18key": "automation.event.field.event.user.isModerator.label"
    },
    "hint": {
      "default": "AutomationUser.isModerator",
      "i18key": "automation.event.field.event.user.isModerator.hint"
    }
  },
  {
    "path": "event.user.isSubscriber",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Is Subscriber",
      "i18key": "automation.event.field.event.user.isSubscriber.label"
    },
    "hint": {
      "default": "AutomationUser.isSubscriber",
      "i18key": "automation.event.field.event.user.isSubscriber.hint"
    }
  },
  {
    "path": "event.user.nickname",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Nickname",
      "i18key": "automation.event.field.event.user.nickname.label"
    },
    "hint": {
      "default": "AutomationUser.nickname",
      "i18key": "automation.event.field.event.user.nickname.hint"
    }
  },
  {
    "path": "event.user.secUid",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Sec Uid",
      "i18key": "automation.event.field.event.user.secUid.label"
    },
    "hint": {
      "default": "AutomationUser.secUid",
      "i18key": "automation.event.field.event.user.secUid.hint"
    }
  },
  {
    "path": "event.user.uniqueId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Unique Id",
      "i18key": "automation.event.field.event.user.uniqueId.label"
    },
    "hint": {
      "default": "AutomationUser.uniqueId",
      "i18key": "automation.event.field.event.user.uniqueId.hint"
    }
  },
  {
    "path": "event.user.userId",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "User Id",
      "i18key": "automation.event.field.event.user.userId.label"
    },
    "hint": {
      "default": "AutomationUser.userId",
      "i18key": "automation.event.field.event.user.userId.hint"
    }
  }
] as const;

const DATA_FIELDS_CHAT_AUTOMATION_DATA = [
  {
    "path": "event.data.args",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Args",
      "i18key": "automation.event.field.event.data.args.label"
    },
    "hint": {
      "default": "ChatAutomationData.args",
      "i18key": "automation.event.field.event.data.args.hint"
    },
    "sourceField": "args"
  },
  {
    "path": "event.data.command",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Command",
      "i18key": "automation.event.field.event.data.command.label"
    },
    "hint": {
      "default": "ChatAutomationData.command",
      "i18key": "automation.event.field.event.data.command.hint"
    },
    "sourceField": "command"
  },
  {
    "path": "event.data.comment",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Comment",
      "i18key": "automation.event.field.event.data.comment.label"
    },
    "hint": {
      "default": "ChatAutomationData.comment",
      "i18key": "automation.event.field.event.data.comment.hint"
    },
    "sourceField": "comment",
    "sourceMethod": "WebcastChatMessage",
    "sourcePath": "content",
    "sourceTransform": "native",
    "sourceJsonPath": "content",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.emotes",
    "tsType": "{ \"emoteType\": number | null; \"id\": string; \"imageUrl\": string | null; \"index\": number | null; \"packageId\": string | null; \"shortcode\": string | null }[]",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Emotes",
      "i18key": "automation.event.field.event.data.emotes.label"
    },
    "hint": {
      "default": "ChatAutomationData.emotes",
      "i18key": "automation.event.field.event.data.emotes.hint"
    },
    "sourceField": "emotes",
    "sourceMethod": "WebcastChatMessage",
    "sourcePath": "emotes",
    "sourceTransform": "normalized-message-array",
    "sourceJsonPath": "emotes",
    "sourceProtoType": "message",
    "sourceCardinality": "repeated"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "ChatAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "ChatAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "ChatAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.prefix",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Prefix",
      "i18key": "automation.event.field.event.data.prefix.label"
    },
    "hint": {
      "default": "ChatAutomationData.prefix",
      "i18key": "automation.event.field.event.data.prefix.hint"
    },
    "sourceField": "prefix"
  }
] as const;

const DATA_FIELDS_EMOTE_CHAT_AUTOMATION_DATA = [
  {
    "path": "event.data.emotes",
    "tsType": "{ \"emoteType\": number | null; \"id\": string; \"imageUrl\": string | null; \"index\": number | null; \"packageId\": string | null; \"shortcode\": string | null }[]",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Emotes",
      "i18key": "automation.event.field.event.data.emotes.label"
    },
    "hint": {
      "default": "EmoteChatAutomationData.emotes",
      "i18key": "automation.event.field.event.data.emotes.hint"
    },
    "sourceField": "emotes",
    "sourceMethod": "WebcastEmoteChatMessage",
    "sourcePath": "emote_list",
    "sourceTransform": "normalized-message-array",
    "sourceJsonPath": "emoteList",
    "sourceProtoType": "message",
    "sourceCardinality": "repeated"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "EmoteChatAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "EmoteChatAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "EmoteChatAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  }
] as const;

const DATA_FIELDS_GIFT_AUTOMATION_DATA = [
  {
    "path": "event.data.aggregation",
    "tsType": "{ \"cumulative\": number; \"diamonds\": number; \"increment\": number } | null",
    "kind": "object",
    "optional": true,
    "label": {
      "default": "Aggregation",
      "i18key": "automation.event.field.event.data.aggregation.label"
    },
    "hint": {
      "default": "GiftAutomationData.aggregation",
      "i18key": "automation.event.field.event.data.aggregation.hint"
    },
    "sourceField": "aggregation"
  },
  {
    "path": "event.data.comboCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Combo Count",
      "i18key": "automation.event.field.event.data.comboCount.label"
    },
    "hint": {
      "default": "GiftAutomationData.comboCount",
      "i18key": "automation.event.field.event.data.comboCount.hint"
    },
    "sourceField": "comboCount",
    "sourceMethod": "WebcastGiftMessage",
    "sourcePath": "combo_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "comboCount",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.diamondCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Diamond Count",
      "i18key": "automation.event.field.event.data.diamondCount.label"
    },
    "hint": {
      "default": "GiftAutomationData.diamondCount",
      "i18key": "automation.event.field.event.data.diamondCount.hint"
    },
    "sourceField": "diamondCount",
    "sourceMethod": "WebcastGiftMessage",
    "sourcePath": "gift.diamond_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "gift.diamondCount",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.giftIconUrl",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Gift Icon Url",
      "i18key": "automation.event.field.event.data.giftIconUrl.label"
    },
    "hint": {
      "default": "GiftAutomationData.giftIconUrl",
      "i18key": "automation.event.field.event.data.giftIconUrl.hint"
    },
    "sourceField": "giftIconUrl"
  },
  {
    "path": "event.data.giftId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Gift Id",
      "i18key": "automation.event.field.event.data.giftId.label"
    },
    "hint": {
      "default": "GiftAutomationData.giftId",
      "i18key": "automation.event.field.event.data.giftId.hint"
    },
    "sourceField": "giftId",
    "sourceMethod": "WebcastGiftMessage",
    "sourcePath": "gift_id",
    "sourceTransform": "u64-to-string",
    "sourceJsonPath": "giftId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.giftName",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Gift Name",
      "i18key": "automation.event.field.event.data.giftName.label"
    },
    "hint": {
      "default": "GiftAutomationData.giftName",
      "i18key": "automation.event.field.event.data.giftName.hint"
    },
    "sourceField": "giftName",
    "sourceMethod": "WebcastGiftMessage",
    "sourcePath": "gift.name",
    "sourceTransform": "native",
    "sourceJsonPath": "gift.name",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.groupId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Group Id",
      "i18key": "automation.event.field.event.data.groupId.label"
    },
    "hint": {
      "default": "GiftAutomationData.groupId",
      "i18key": "automation.event.field.event.data.groupId.hint"
    },
    "sourceField": "groupId",
    "sourceMethod": "WebcastGiftMessage",
    "sourcePath": "group_id",
    "sourceTransform": "integer-to-string",
    "sourceJsonPath": "groupId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "GiftAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "GiftAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "GiftAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.repeatCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Repeat Count",
      "i18key": "automation.event.field.event.data.repeatCount.label"
    },
    "hint": {
      "default": "GiftAutomationData.repeatCount",
      "i18key": "automation.event.field.event.data.repeatCount.hint"
    },
    "sourceField": "repeatCount",
    "sourceMethod": "WebcastGiftMessage",
    "sourcePath": "repeat_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "repeatCount",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.repeatEnd",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Repeat End",
      "i18key": "automation.event.field.event.data.repeatEnd.label"
    },
    "hint": {
      "default": "GiftAutomationData.repeatEnd",
      "i18key": "automation.event.field.event.data.repeatEnd.hint"
    },
    "sourceField": "repeatEnd",
    "sourceMethod": "WebcastGiftMessage",
    "sourcePath": "repeat_end",
    "sourceTransform": "nonzero-to-boolean",
    "sourceJsonPath": "repeatEnd",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.streakable",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Streakable",
      "i18key": "automation.event.field.event.data.streakable.label"
    },
    "hint": {
      "default": "GiftAutomationData.streakable",
      "i18key": "automation.event.field.event.data.streakable.hint"
    },
    "sourceField": "streakable"
  }
] as const;

const DATA_FIELDS_LIKE_AUTOMATION_DATA = [
  {
    "path": "event.data.aggregation",
    "tsType": "{ \"global\": { \"previous\": number; \"total\": number } | null; \"user\": { \"previous\": number; \"total\": number } | null } | null",
    "kind": "object",
    "optional": true,
    "label": {
      "default": "Aggregation",
      "i18key": "automation.event.field.event.data.aggregation.label"
    },
    "hint": {
      "default": "LikeAutomationData.aggregation",
      "i18key": "automation.event.field.event.data.aggregation.hint"
    },
    "sourceField": "aggregation"
  },
  {
    "path": "event.data.count",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Count",
      "i18key": "automation.event.field.event.data.count.label"
    },
    "hint": {
      "default": "LikeAutomationData.count",
      "i18key": "automation.event.field.event.data.count.hint"
    },
    "sourceField": "count",
    "sourceMethod": "WebcastLikeMessage",
    "sourcePath": "count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "count",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "LikeAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "LikeAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "LikeAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.total",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Total",
      "i18key": "automation.event.field.event.data.total.label"
    },
    "hint": {
      "default": "LikeAutomationData.total",
      "i18key": "automation.event.field.event.data.total.hint"
    },
    "sourceField": "total",
    "sourceMethod": "WebcastLikeMessage",
    "sourcePath": "total",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "total",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_SOCIAL_AUTOMATION_DATA = [
  {
    "path": "event.data.action",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Action",
      "i18key": "automation.event.field.event.data.action.label"
    },
    "hint": {
      "default": "SocialAutomationData.action",
      "i18key": "automation.event.field.event.data.action.hint"
    },
    "sourceField": "action",
    "sourceMethod": "WebcastSocialMessage",
    "sourcePath": "action",
    "sourceTransform": "native",
    "sourceJsonPath": "action",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.followCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Follow Count",
      "i18key": "automation.event.field.event.data.followCount.label"
    },
    "hint": {
      "default": "SocialAutomationData.followCount",
      "i18key": "automation.event.field.event.data.followCount.hint"
    },
    "sourceField": "followCount",
    "sourceMethod": "WebcastSocialMessage",
    "sourcePath": "follow_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "followCount",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "SocialAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "SocialAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "SocialAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.shareCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Share Count",
      "i18key": "automation.event.field.event.data.shareCount.label"
    },
    "hint": {
      "default": "SocialAutomationData.shareCount",
      "i18key": "automation.event.field.event.data.shareCount.hint"
    },
    "sourceField": "shareCount",
    "sourceMethod": "WebcastSocialMessage",
    "sourcePath": "share_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "shareCount",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_MEMBER_AUTOMATION_DATA = [
  {
    "path": "event.data.action",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Action",
      "i18key": "automation.event.field.event.data.action.label"
    },
    "hint": {
      "default": "MemberAutomationData.action",
      "i18key": "automation.event.field.event.data.action.hint"
    },
    "sourceField": "action",
    "sourceMethod": "WebcastMemberMessage",
    "sourcePath": "action",
    "sourceTransform": "native",
    "sourceJsonPath": "action",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "MemberAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.memberCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Member Count",
      "i18key": "automation.event.field.event.data.memberCount.label"
    },
    "hint": {
      "default": "MemberAutomationData.memberCount",
      "i18key": "automation.event.field.event.data.memberCount.hint"
    },
    "sourceField": "memberCount",
    "sourceMethod": "WebcastMemberMessage",
    "sourcePath": "member_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "memberCount",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "MemberAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "MemberAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  }
] as const;

const DATA_FIELDS_ROOM_STATS_AUTOMATION_DATA = [
  {
    "path": "event.data.anonymous",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Anonymous",
      "i18key": "automation.event.field.event.data.anonymous.label"
    },
    "hint": {
      "default": "RoomStatsAutomationData.anonymous",
      "i18key": "automation.event.field.event.data.anonymous.hint"
    },
    "sourceField": "anonymous",
    "sourceMethod": "WebcastRoomUserSeqMessage",
    "sourcePath": "anonymous",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "anonymous",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "RoomStatsAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "RoomStatsAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "RoomStatsAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.popularity",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Popularity",
      "i18key": "automation.event.field.event.data.popularity.label"
    },
    "hint": {
      "default": "RoomStatsAutomationData.popularity",
      "i18key": "automation.event.field.event.data.popularity.hint"
    },
    "sourceField": "popularity",
    "sourceMethod": "WebcastRoomUserSeqMessage",
    "sourcePath": "popularity",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "popularity",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.totalUsers",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Total Users",
      "i18key": "automation.event.field.event.data.totalUsers.label"
    },
    "hint": {
      "default": "RoomStatsAutomationData.totalUsers",
      "i18key": "automation.event.field.event.data.totalUsers.hint"
    },
    "sourceField": "totalUsers",
    "sourceMethod": "WebcastRoomUserSeqMessage",
    "sourcePath": "total_user",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "totalUser",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.viewers",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Viewers",
      "i18key": "automation.event.field.event.data.viewers.label"
    },
    "hint": {
      "default": "RoomStatsAutomationData.viewers",
      "i18key": "automation.event.field.event.data.viewers.hint"
    },
    "sourceField": "viewers",
    "sourceMethod": "WebcastRoomUserSeqMessage",
    "sourcePath": "total",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "total",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_CONNECTION_AUTOMATION_DATA = [
  {
    "path": "event.data.roomId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Room Id",
      "i18key": "automation.event.field.event.data.roomId.label"
    },
    "hint": {
      "default": "ConnectionAutomationData.roomId",
      "i18key": "automation.event.field.event.data.roomId.hint"
    },
    "sourceField": "roomId"
  },
  {
    "path": "event.data.uniqueId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Unique Id",
      "i18key": "automation.event.field.event.data.uniqueId.label"
    },
    "hint": {
      "default": "ConnectionAutomationData.uniqueId",
      "i18key": "automation.event.field.event.data.uniqueId.hint"
    },
    "sourceField": "uniqueId"
  }
] as const;

const DATA_FIELDS_SUBSCRIBE_AUTOMATION_DATA = [
  {
    "path": "event.data.exhibitionType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Exhibition Type",
      "i18key": "automation.event.field.event.data.exhibitionType.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.exhibitionType",
      "i18key": "automation.event.field.event.data.exhibitionType.hint"
    },
    "sourceField": "exhibitionType",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "exhibition_type",
    "sourceTransform": "native",
    "sourceJsonPath": "exhibitionType",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.giftSource",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Gift Source",
      "i18key": "automation.event.field.event.data.giftSource.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.giftSource",
      "i18key": "automation.event.field.event.data.giftSource.hint"
    },
    "sourceField": "giftSource",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "gift_source",
    "sourceTransform": "native",
    "sourceJsonPath": "giftSource",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isCustom",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is Custom",
      "i18key": "automation.event.field.event.data.isCustom.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.isCustom",
      "i18key": "automation.event.field.event.data.isCustom.hint"
    },
    "sourceField": "isCustom",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "is_custom",
    "sourceTransform": "native",
    "sourceJsonPath": "isCustom",
    "sourceProtoType": "bool",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.isSend",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is Send",
      "i18key": "automation.event.field.event.data.isSend.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.isSend",
      "i18key": "automation.event.field.event.data.isSend.hint"
    },
    "sourceField": "isSend",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "is_send",
    "sourceTransform": "native",
    "sourceJsonPath": "isSend",
    "sourceProtoType": "bool",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.messageDisplayStyle",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Message Display Style",
      "i18key": "automation.event.field.event.data.messageDisplayStyle.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.messageDisplayStyle",
      "i18key": "automation.event.field.event.data.messageDisplayStyle.hint"
    },
    "sourceField": "messageDisplayStyle",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "message_display_style",
    "sourceTransform": "native",
    "sourceJsonPath": "messageDisplayStyle",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.messageType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Message Type",
      "i18key": "automation.event.field.event.data.messageType.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.messageType",
      "i18key": "automation.event.field.event.data.messageType.hint"
    },
    "sourceField": "messageType",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "message_type",
    "sourceTransform": "native",
    "sourceJsonPath": "messageType",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.oldSubscribeStatus",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Old Subscribe Status",
      "i18key": "automation.event.field.event.data.oldSubscribeStatus.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.oldSubscribeStatus",
      "i18key": "automation.event.field.event.data.oldSubscribeStatus.hint"
    },
    "sourceField": "oldSubscribeStatus",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "old_subscribe_status",
    "sourceTransform": "native",
    "sourceJsonPath": "oldSubscribeStatus",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.packageId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Package Id",
      "i18key": "automation.event.field.event.data.packageId.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.packageId",
      "i18key": "automation.event.field.event.data.packageId.hint"
    },
    "sourceField": "packageId",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "package_id",
    "sourceTransform": "native",
    "sourceJsonPath": "packageId",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.subMonth",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Sub Month",
      "i18key": "automation.event.field.event.data.subMonth.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.subMonth",
      "i18key": "automation.event.field.event.data.subMonth.hint"
    },
    "sourceField": "subMonth",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "sub_month",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "subMonth",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.subscribeType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Subscribe Type",
      "i18key": "automation.event.field.event.data.subscribeType.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.subscribeType",
      "i18key": "automation.event.field.event.data.subscribeType.hint"
    },
    "sourceField": "subscribeType",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "subscribe_type",
    "sourceTransform": "native",
    "sourceJsonPath": "subscribeType",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.subscribingStatus",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Subscribing Status",
      "i18key": "automation.event.field.event.data.subscribingStatus.label"
    },
    "hint": {
      "default": "SubscribeAutomationData.subscribingStatus",
      "i18key": "automation.event.field.event.data.subscribingStatus.hint"
    },
    "sourceField": "subscribingStatus",
    "sourceMethod": "WebcastSubNotifyMessage",
    "sourcePath": "subscribing_status",
    "sourceTransform": "native",
    "sourceJsonPath": "subscribingStatus",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_ENVELOPE_AUTOMATION_DATA = [
  {
    "path": "event.data.businessType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Business Type",
      "i18key": "automation.event.field.event.data.businessType.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.businessType",
      "i18key": "automation.event.field.event.data.businessType.hint"
    },
    "sourceField": "businessType",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.business_type",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.businessType",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.createAt",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Create At",
      "i18key": "automation.event.field.event.data.createAt.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.createAt",
      "i18key": "automation.event.field.event.data.createAt.hint"
    },
    "sourceField": "createAt",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.create_at",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.createAt",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.diamondCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Diamond Count",
      "i18key": "automation.event.field.event.data.diamondCount.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.diamondCount",
      "i18key": "automation.event.field.event.data.diamondCount.hint"
    },
    "sourceField": "diamondCount",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.diamond_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "envelopeInfo.diamondCount",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.display",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Display",
      "i18key": "automation.event.field.event.data.display.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.display",
      "i18key": "automation.event.field.event.data.display.hint"
    },
    "sourceField": "display",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "display",
    "sourceTransform": "native",
    "sourceJsonPath": "display",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.envelopeId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Envelope Id",
      "i18key": "automation.event.field.event.data.envelopeId.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.envelopeId",
      "i18key": "automation.event.field.event.data.envelopeId.hint"
    },
    "sourceField": "envelopeId",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.envelope_id",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.envelopeId",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.envelopeIdc",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Envelope Idc",
      "i18key": "automation.event.field.event.data.envelopeIdc.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.envelopeIdc",
      "i18key": "automation.event.field.event.data.envelopeIdc.hint"
    },
    "sourceField": "envelopeIdc",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.envelope_idc",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.envelopeIdc",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.followShowStatus",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Follow Show Status",
      "i18key": "automation.event.field.event.data.followShowStatus.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.followShowStatus",
      "i18key": "automation.event.field.event.data.followShowStatus.hint"
    },
    "sourceField": "followShowStatus",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.follow_show_status",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.followShowStatus",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.peopleCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "People Count",
      "i18key": "automation.event.field.event.data.peopleCount.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.peopleCount",
      "i18key": "automation.event.field.event.data.peopleCount.hint"
    },
    "sourceField": "peopleCount",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.people_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "envelopeInfo.peopleCount",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.roomId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Room Id",
      "i18key": "automation.event.field.event.data.roomId.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.roomId",
      "i18key": "automation.event.field.event.data.roomId.hint"
    },
    "sourceField": "roomId",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.room_id",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.roomId",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.sendUserAvatarUrl",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Send User Avatar Url",
      "i18key": "automation.event.field.event.data.sendUserAvatarUrl.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.sendUserAvatarUrl",
      "i18key": "automation.event.field.event.data.sendUserAvatarUrl.hint"
    },
    "sourceField": "sendUserAvatarUrl"
  },
  {
    "path": "event.data.sendUserId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Send User Id",
      "i18key": "automation.event.field.event.data.sendUserId.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.sendUserId",
      "i18key": "automation.event.field.event.data.sendUserId.hint"
    },
    "sourceField": "sendUserId",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.send_user_id",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.sendUserId",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.sendUserName",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Send User Name",
      "i18key": "automation.event.field.event.data.sendUserName.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.sendUserName",
      "i18key": "automation.event.field.event.data.sendUserName.hint"
    },
    "sourceField": "sendUserName",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.send_user_name",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.sendUserName",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.skinId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Skin Id",
      "i18key": "automation.event.field.event.data.skinId.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.skinId",
      "i18key": "automation.event.field.event.data.skinId.hint"
    },
    "sourceField": "skinId",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.skin_id",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.skinId",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.superFanCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Super Fan Count",
      "i18key": "automation.event.field.event.data.superFanCount.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.superFanCount",
      "i18key": "automation.event.field.event.data.superFanCount.hint"
    },
    "sourceField": "superFanCount",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.super_fan_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "envelopeInfo.superFanCount",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.unpackAt",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Unpack At",
      "i18key": "automation.event.field.event.data.unpackAt.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.unpackAt",
      "i18key": "automation.event.field.event.data.unpackAt.hint"
    },
    "sourceField": "unpackAt",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.unpack_at",
    "sourceTransform": "native",
    "sourceJsonPath": "envelopeInfo.unpackAt",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.voteCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Vote Count",
      "i18key": "automation.event.field.event.data.voteCount.label"
    },
    "hint": {
      "default": "EnvelopeAutomationData.voteCount",
      "i18key": "automation.event.field.event.data.voteCount.hint"
    },
    "sourceField": "voteCount",
    "sourceMethod": "WebcastEnvelopeMessage",
    "sourcePath": "envelope_info.vote_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "envelopeInfo.voteCount",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_CONTROL_AUTOMATION_DATA = [
  {
    "path": "event.data.action",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Action",
      "i18key": "automation.event.field.event.data.action.label"
    },
    "hint": {
      "default": "ControlAutomationData.action",
      "i18key": "automation.event.field.event.data.action.hint"
    },
    "sourceField": "action",
    "sourceMethod": "WebcastControlMessage",
    "sourcePath": "action",
    "sourceTransform": "native",
    "sourceJsonPath": "action",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.floatStyle",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Float Style",
      "i18key": "automation.event.field.event.data.floatStyle.label"
    },
    "hint": {
      "default": "ControlAutomationData.floatStyle",
      "i18key": "automation.event.field.event.data.floatStyle.hint"
    },
    "sourceField": "floatStyle",
    "sourceMethod": "WebcastControlMessage",
    "sourcePath": "float_style",
    "sourceTransform": "native",
    "sourceJsonPath": "floatStyle",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.floatText",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Float Text",
      "i18key": "automation.event.field.event.data.floatText.label"
    },
    "hint": {
      "default": "ControlAutomationData.floatText",
      "i18key": "automation.event.field.event.data.floatText.hint"
    },
    "sourceField": "floatText"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "ControlAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.kind",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Kind",
      "i18key": "automation.event.field.event.data.kind.label"
    },
    "hint": {
      "default": "ControlAutomationData.kind",
      "i18key": "automation.event.field.event.data.kind.hint"
    },
    "sourceField": "kind"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "ControlAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "ControlAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.perceptionAudienceText",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Perception Audience Text",
      "i18key": "automation.event.field.event.data.perceptionAudienceText.label"
    },
    "hint": {
      "default": "ControlAutomationData.perceptionAudienceText",
      "i18key": "automation.event.field.event.data.perceptionAudienceText.hint"
    },
    "sourceField": "perceptionAudienceText"
  },
  {
    "path": "event.data.tips",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Tips",
      "i18key": "automation.event.field.event.data.tips.label"
    },
    "hint": {
      "default": "ControlAutomationData.tips",
      "i18key": "automation.event.field.event.data.tips.hint"
    },
    "sourceField": "tips",
    "sourceMethod": "WebcastControlMessage",
    "sourcePath": "tips",
    "sourceTransform": "native",
    "sourceJsonPath": "tips",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_QUESTION_AUTOMATION_DATA = [
  {
    "path": "event.data.answerFrom",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Answer From",
      "i18key": "automation.event.field.event.data.answerFrom.label"
    },
    "hint": {
      "default": "QuestionAutomationData.answerFrom",
      "i18key": "automation.event.field.event.data.answerFrom.hint"
    },
    "sourceField": "answerFrom",
    "sourceMethod": "WebcastQuestionNewMessage",
    "sourcePath": "data.answer_from",
    "sourceTransform": "native",
    "sourceJsonPath": "data.answerFrom",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.answerStatus",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Answer Status",
      "i18key": "automation.event.field.event.data.answerStatus.label"
    },
    "hint": {
      "default": "QuestionAutomationData.answerStatus",
      "i18key": "automation.event.field.event.data.answerStatus.hint"
    },
    "sourceField": "answerStatus",
    "sourceMethod": "WebcastQuestionNewMessage",
    "sourcePath": "data.answer_status",
    "sourceTransform": "native",
    "sourceJsonPath": "data.answerStatus",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.content",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Content",
      "i18key": "automation.event.field.event.data.content.label"
    },
    "hint": {
      "default": "QuestionAutomationData.content",
      "i18key": "automation.event.field.event.data.content.hint"
    },
    "sourceField": "content",
    "sourceMethod": "WebcastQuestionNewMessage",
    "sourcePath": "data.content",
    "sourceTransform": "native",
    "sourceJsonPath": "data.content",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.createFrom",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Create From",
      "i18key": "automation.event.field.event.data.createFrom.label"
    },
    "hint": {
      "default": "QuestionAutomationData.createFrom",
      "i18key": "automation.event.field.event.data.createFrom.hint"
    },
    "sourceField": "createFrom",
    "sourceMethod": "WebcastQuestionNewMessage",
    "sourcePath": "data.create_from",
    "sourceTransform": "native",
    "sourceJsonPath": "data.createFrom",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.createTime",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Create Time",
      "i18key": "automation.event.field.event.data.createTime.label"
    },
    "hint": {
      "default": "QuestionAutomationData.createTime",
      "i18key": "automation.event.field.event.data.createTime.hint"
    },
    "sourceField": "createTime",
    "sourceMethod": "WebcastQuestionNewMessage",
    "sourcePath": "data.create_time",
    "sourceTransform": "native",
    "sourceJsonPath": "data.createTime",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "QuestionAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "QuestionAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "QuestionAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.questionId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Question Id",
      "i18key": "automation.event.field.event.data.questionId.label"
    },
    "hint": {
      "default": "QuestionAutomationData.questionId",
      "i18key": "automation.event.field.event.data.questionId.hint"
    },
    "sourceField": "questionId",
    "sourceMethod": "WebcastQuestionNewMessage",
    "sourcePath": "data.question_id",
    "sourceTransform": "native",
    "sourceJsonPath": "data.questionId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_ROOM_PIN_AUTOMATION_DATA = [
  {
    "path": "event.data.action",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Action",
      "i18key": "automation.event.field.event.data.action.label"
    },
    "hint": {
      "default": "RoomPinAutomationData.action",
      "i18key": "automation.event.field.event.data.action.hint"
    },
    "sourceField": "action",
    "sourceMethod": "WebcastRoomPinMessage",
    "sourcePath": "action",
    "sourceTransform": "native",
    "sourceJsonPath": "action",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.displayDuration",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Display Duration",
      "i18key": "automation.event.field.event.data.displayDuration.label"
    },
    "hint": {
      "default": "RoomPinAutomationData.displayDuration",
      "i18key": "automation.event.field.event.data.displayDuration.hint"
    },
    "sourceField": "displayDuration",
    "sourceMethod": "WebcastRoomPinMessage",
    "sourcePath": "display_duration",
    "sourceTransform": "native",
    "sourceJsonPath": "displayDuration",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.ecStreamerKey",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Ec Streamer Key",
      "i18key": "automation.event.field.event.data.ecStreamerKey.label"
    },
    "hint": {
      "default": "RoomPinAutomationData.ecStreamerKey",
      "i18key": "automation.event.field.event.data.ecStreamerKey.hint"
    },
    "sourceField": "ecStreamerKey",
    "sourceMethod": "WebcastRoomPinMessage",
    "sourcePath": "ec_streamer_key",
    "sourceTransform": "native",
    "sourceJsonPath": "ecStreamerKey",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "RoomPinAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "RoomPinAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "RoomPinAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.pinMsgId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Pin Msg Id",
      "i18key": "automation.event.field.event.data.pinMsgId.label"
    },
    "hint": {
      "default": "RoomPinAutomationData.pinMsgId",
      "i18key": "automation.event.field.event.data.pinMsgId.hint"
    },
    "sourceField": "pinMsgId",
    "sourceMethod": "WebcastRoomPinMessage",
    "sourcePath": "pin_msg_id",
    "sourceTransform": "native",
    "sourceJsonPath": "pinMsgId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.pinTime",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Pin Time",
      "i18key": "automation.event.field.event.data.pinTime.label"
    },
    "hint": {
      "default": "RoomPinAutomationData.pinTime",
      "i18key": "automation.event.field.event.data.pinTime.hint"
    },
    "sourceField": "pinTime",
    "sourceMethod": "WebcastRoomPinMessage",
    "sourcePath": "pin_time",
    "sourceTransform": "native",
    "sourceJsonPath": "pinTime",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.pinnedMethod",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Pinned Method",
      "i18key": "automation.event.field.event.data.pinnedMethod.label"
    },
    "hint": {
      "default": "RoomPinAutomationData.pinnedMethod",
      "i18key": "automation.event.field.event.data.pinnedMethod.hint"
    },
    "sourceField": "pinnedMethod",
    "sourceMethod": "WebcastRoomPinMessage",
    "sourcePath": "method",
    "sourceTransform": "native",
    "sourceJsonPath": "method",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_ROOM_AUTOMATION_DATA = [
  {
    "path": "event.data.content",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Content",
      "i18key": "automation.event.field.event.data.content.label"
    },
    "hint": {
      "default": "RoomAutomationData.content",
      "i18key": "automation.event.field.event.data.content.hint"
    },
    "sourceField": "content",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "content",
    "sourceTransform": "native",
    "sourceJsonPath": "content",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.iconUrl",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Icon Url",
      "i18key": "automation.event.field.event.data.iconUrl.label"
    },
    "hint": {
      "default": "RoomAutomationData.iconUrl",
      "i18key": "automation.event.field.event.data.iconUrl.hint"
    },
    "sourceField": "iconUrl"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "RoomAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.isWelcome",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is Welcome",
      "i18key": "automation.event.field.event.data.isWelcome.label"
    },
    "hint": {
      "default": "RoomAutomationData.isWelcome",
      "i18key": "automation.event.field.event.data.isWelcome.hint"
    },
    "sourceField": "isWelcome",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "is_welcome",
    "sourceTransform": "native",
    "sourceJsonPath": "isWelcome",
    "sourceProtoType": "bool",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "RoomAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "RoomAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.scene",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Scene",
      "i18key": "automation.event.field.event.data.scene.label"
    },
    "hint": {
      "default": "RoomAutomationData.scene",
      "i18key": "automation.event.field.event.data.scene.hint"
    },
    "sourceField": "scene",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "scene",
    "sourceTransform": "native",
    "sourceJsonPath": "scene",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.schema",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Schema",
      "i18key": "automation.event.field.event.data.schema.label"
    },
    "hint": {
      "default": "RoomAutomationData.schema",
      "i18key": "automation.event.field.event.data.schema.hint"
    },
    "sourceField": "schema",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "schema",
    "sourceTransform": "native",
    "sourceJsonPath": "schema",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.showDurationMs",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Show Duration Ms",
      "i18key": "automation.event.field.event.data.showDurationMs.label"
    },
    "hint": {
      "default": "RoomAutomationData.showDurationMs",
      "i18key": "automation.event.field.event.data.showDurationMs.hint"
    },
    "sourceField": "showDurationMs",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "show_duration_ms",
    "sourceTransform": "native",
    "sourceJsonPath": "showDurationMs",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.signature",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Signature",
      "i18key": "automation.event.field.event.data.signature.label"
    },
    "hint": {
      "default": "RoomAutomationData.signature",
      "i18key": "automation.event.field.event.data.signature.hint"
    },
    "sourceField": "signature",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "signature",
    "sourceTransform": "native",
    "sourceJsonPath": "signature",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.signatureVersion",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Signature Version",
      "i18key": "automation.event.field.event.data.signatureVersion.label"
    },
    "hint": {
      "default": "RoomAutomationData.signatureVersion",
      "i18key": "automation.event.field.event.data.signatureVersion.hint"
    },
    "sourceField": "signatureVersion",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "signature_version",
    "sourceTransform": "native",
    "sourceJsonPath": "signatureVersion",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.source",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Source",
      "i18key": "automation.event.field.event.data.source.label"
    },
    "hint": {
      "default": "RoomAutomationData.source",
      "i18key": "automation.event.field.event.data.source.hint"
    },
    "sourceField": "source",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "source",
    "sourceTransform": "native",
    "sourceJsonPath": "source",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.subScene",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Sub Scene",
      "i18key": "automation.event.field.event.data.subScene.label"
    },
    "hint": {
      "default": "RoomAutomationData.subScene",
      "i18key": "automation.event.field.event.data.subScene.hint"
    },
    "sourceField": "subScene",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "sub_scene",
    "sourceTransform": "native",
    "sourceJsonPath": "subScene",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.supportLandscape",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Support Landscape",
      "i18key": "automation.event.field.event.data.supportLandscape.label"
    },
    "hint": {
      "default": "RoomAutomationData.supportLandscape",
      "i18key": "automation.event.field.event.data.supportLandscape.hint"
    },
    "sourceField": "supportLandscape",
    "sourceMethod": "WebcastRoomMessage",
    "sourcePath": "supprot_landscape",
    "sourceTransform": "native",
    "sourceJsonPath": "supprotLandscape",
    "sourceProtoType": "bool",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_BANNER_AUTOMATION_DATA = [
  {
    "path": "event.data.describe",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Describe",
      "i18key": "automation.event.field.event.data.describe.label"
    },
    "hint": {
      "default": "BannerAutomationData.describe",
      "i18key": "automation.event.field.event.data.describe.hint"
    },
    "sourceField": "describe",
    "sourceMethod": "WebcastInRoomBannerMessage",
    "sourcePath": "common.describe",
    "sourceTransform": "native",
    "sourceJsonPath": "common.describe",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.displayText",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Display Text",
      "i18key": "automation.event.field.event.data.displayText.label"
    },
    "hint": {
      "default": "BannerAutomationData.displayText",
      "i18key": "automation.event.field.event.data.displayText.hint"
    },
    "sourceField": "displayText"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "BannerAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "BannerAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "BannerAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  }
] as const;

const DATA_FIELDS_GOAL_UPDATE_AUTOMATION_DATA = [
  {
    "path": "event.data.contributeCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Contribute Count",
      "i18key": "automation.event.field.event.data.contributeCount.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.contributeCount",
      "i18key": "automation.event.field.event.data.contributeCount.hint"
    },
    "sourceField": "contributeCount",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "contribute_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "contributeCount",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.contributeScore",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Contribute Score",
      "i18key": "automation.event.field.event.data.contributeScore.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.contributeScore",
      "i18key": "automation.event.field.event.data.contributeScore.hint"
    },
    "sourceField": "contributeScore",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "contribute_score",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "contributeScore",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.contributeSubgoal",
    "tsType": "{ \"giftDiamondCount\": number; \"giftName\": string; \"id\": number; \"idStr\": string; \"progress\": number; \"recommendedHeader\": string; \"recommendedText\": string; \"subgoalType\": number; \"target\": number } | null",
    "kind": "object",
    "optional": true,
    "label": {
      "default": "Contribute Subgoal",
      "i18key": "automation.event.field.event.data.contributeSubgoal.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.contributeSubgoal",
      "i18key": "automation.event.field.event.data.contributeSubgoal.hint"
    },
    "sourceField": "contributeSubgoal"
  },
  {
    "path": "event.data.contributorAvatarUrl",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Contributor Avatar Url",
      "i18key": "automation.event.field.event.data.contributorAvatarUrl.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.contributorAvatarUrl",
      "i18key": "automation.event.field.event.data.contributorAvatarUrl.hint"
    },
    "sourceField": "contributorAvatarUrl"
  },
  {
    "path": "event.data.contributorDisplayId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Contributor Display Id",
      "i18key": "automation.event.field.event.data.contributorDisplayId.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.contributorDisplayId",
      "i18key": "automation.event.field.event.data.contributorDisplayId.hint"
    },
    "sourceField": "contributorDisplayId",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "contributor_display_id",
    "sourceTransform": "native",
    "sourceJsonPath": "contributorDisplayId",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.contributorId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Contributor Id",
      "i18key": "automation.event.field.event.data.contributorId.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.contributorId",
      "i18key": "automation.event.field.event.data.contributorId.hint"
    },
    "sourceField": "contributorId",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "contributor_id",
    "sourceTransform": "native",
    "sourceJsonPath": "contributorId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.contributorIdStr",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Contributor Id Str",
      "i18key": "automation.event.field.event.data.contributorIdStr.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.contributorIdStr",
      "i18key": "automation.event.field.event.data.contributorIdStr.hint"
    },
    "sourceField": "contributorIdStr",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "contributor_id_str",
    "sourceTransform": "native",
    "sourceJsonPath": "contributorIdStr",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.giftRepeatCount",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Gift Repeat Count",
      "i18key": "automation.event.field.event.data.giftRepeatCount.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.giftRepeatCount",
      "i18key": "automation.event.field.event.data.giftRepeatCount.hint"
    },
    "sourceField": "giftRepeatCount",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "gift_repeat_count",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "giftRepeatCount",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.goalDescription",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Goal Description",
      "i18key": "automation.event.field.event.data.goalDescription.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.goalDescription",
      "i18key": "automation.event.field.event.data.goalDescription.hint"
    },
    "sourceField": "goalDescription",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "goal.description",
    "sourceTransform": "native",
    "sourceJsonPath": "goal.description",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.goalExtra",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Goal Extra",
      "i18key": "automation.event.field.event.data.goalExtra.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.goalExtra",
      "i18key": "automation.event.field.event.data.goalExtra.hint"
    },
    "sourceField": "goalExtra",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "goal_extra",
    "sourceTransform": "native",
    "sourceJsonPath": "goalExtra",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.goalId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Goal Id",
      "i18key": "automation.event.field.event.data.goalId.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.goalId",
      "i18key": "automation.event.field.event.data.goalId.hint"
    },
    "sourceField": "goalId",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "goal.id",
    "sourceTransform": "native",
    "sourceJsonPath": "goal.id",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.goalIdStr",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Goal Id Str",
      "i18key": "automation.event.field.event.data.goalIdStr.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.goalIdStr",
      "i18key": "automation.event.field.event.data.goalIdStr.hint"
    },
    "sourceField": "goalIdStr",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "goal.id_str",
    "sourceTransform": "native",
    "sourceJsonPath": "goal.idStr",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.goalStatus",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Goal Status",
      "i18key": "automation.event.field.event.data.goalStatus.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.goalStatus",
      "i18key": "automation.event.field.event.data.goalStatus.hint"
    },
    "sourceField": "goalStatus",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "goal.status",
    "sourceTransform": "native",
    "sourceJsonPath": "goal.status",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.goalType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Goal Type",
      "i18key": "automation.event.field.event.data.goalType.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.goalType",
      "i18key": "automation.event.field.event.data.goalType.hint"
    },
    "sourceField": "goalType",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "goal.type",
    "sourceTransform": "native",
    "sourceJsonPath": "goal.type",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.indicatorKey",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Indicator Key",
      "i18key": "automation.event.field.event.data.indicatorKey.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.indicatorKey",
      "i18key": "automation.event.field.event.data.indicatorKey.hint"
    },
    "sourceField": "indicatorKey",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "indicator.key",
    "sourceTransform": "native",
    "sourceJsonPath": "indicator.key",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.indicatorOp",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Indicator Op",
      "i18key": "automation.event.field.event.data.indicatorOp.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.indicatorOp",
      "i18key": "automation.event.field.event.data.indicatorOp.hint"
    },
    "sourceField": "indicatorOp",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "indicator.op",
    "sourceTransform": "native",
    "sourceJsonPath": "indicator.op",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.pinInfo",
    "tsType": "{ \"pin\": boolean; \"pinEndTime\": number; \"subGoalId\": number; \"subGoalIdStr\": string; \"unpin\": boolean } | null",
    "kind": "object",
    "optional": true,
    "label": {
      "default": "Pin Info",
      "i18key": "automation.event.field.event.data.pinInfo.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.pinInfo",
      "i18key": "automation.event.field.event.data.pinInfo.hint"
    },
    "sourceField": "pinInfo"
  },
  {
    "path": "event.data.statsTotalCoins",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Stats Total Coins",
      "i18key": "automation.event.field.event.data.statsTotalCoins.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.statsTotalCoins",
      "i18key": "automation.event.field.event.data.statsTotalCoins.hint"
    },
    "sourceField": "statsTotalCoins",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "goal.stats.total_coins",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "goal.stats.totalCoins",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.statsTotalContributor",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Stats Total Contributor",
      "i18key": "automation.event.field.event.data.statsTotalContributor.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.statsTotalContributor",
      "i18key": "automation.event.field.event.data.statsTotalContributor.hint"
    },
    "sourceField": "statsTotalContributor",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "goal.stats.total_contributor",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "goal.stats.totalContributor",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.subGoals",
    "tsType": "{ \"giftDiamondCount\": number; \"giftName\": string; \"id\": number; \"idStr\": string; \"progress\": number; \"recommendedHeader\": string; \"recommendedText\": string; \"subgoalType\": number; \"target\": number }[]",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Sub Goals",
      "i18key": "automation.event.field.event.data.subGoals.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.subGoals",
      "i18key": "automation.event.field.event.data.subGoals.hint"
    },
    "sourceField": "subGoals",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "goal.sub_goals",
    "sourceTransform": "normalized-message-array",
    "sourceJsonPath": "goal.subGoals",
    "sourceProtoType": "message",
    "sourceCardinality": "repeated"
  },
  {
    "path": "event.data.updateSource",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Update Source",
      "i18key": "automation.event.field.event.data.updateSource.label"
    },
    "hint": {
      "default": "GoalUpdateAutomationData.updateSource",
      "i18key": "automation.event.field.event.data.updateSource.hint"
    },
    "sourceField": "updateSource",
    "sourceMethod": "WebcastGoalUpdateMessage",
    "sourcePath": "update_source",
    "sourceTransform": "native",
    "sourceJsonPath": "updateSource",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_LINK_MIC_AUTOMATION_DATA = [
  {
    "path": "event.data.anchorLinkmicId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Anchor Linkmic Id",
      "i18key": "automation.event.field.event.data.anchorLinkmicId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.anchorLinkmicId",
      "i18key": "automation.event.field.event.data.anchorLinkmicId.hint"
    },
    "sourceField": "anchorLinkmicId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "anchor_linkmic_id",
    "sourceTransform": "native",
    "sourceJsonPath": "anchorLinkmicId",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.anchorLinkmicIdStr",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Anchor Linkmic Id Str",
      "i18key": "automation.event.field.event.data.anchorLinkmicIdStr.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.anchorLinkmicIdStr",
      "i18key": "automation.event.field.event.data.anchorLinkmicIdStr.hint"
    },
    "sourceField": "anchorLinkmicIdStr",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "anchor_linkmic_id_str",
    "sourceTransform": "native",
    "sourceJsonPath": "anchorLinkmicIdStr",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.answer",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Answer",
      "i18key": "automation.event.field.event.data.answer.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.answer",
      "i18key": "automation.event.field.event.data.answer.hint"
    },
    "sourceField": "answer",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "answer",
    "sourceTransform": "native",
    "sourceJsonPath": "answer",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.channelId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Channel Id",
      "i18key": "automation.event.field.event.data.channelId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.channelId",
      "i18key": "automation.event.field.event.data.channelId.hint"
    },
    "sourceField": "channelId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "channel_id",
    "sourceTransform": "native",
    "sourceJsonPath": "channelId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.confluenceType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Confluence Type",
      "i18key": "automation.event.field.event.data.confluenceType.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.confluenceType",
      "i18key": "automation.event.field.event.data.confluenceType.hint"
    },
    "sourceField": "confluenceType",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "confluence_type",
    "sourceTransform": "native",
    "sourceJsonPath": "confluenceType",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.dimension",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Dimension",
      "i18key": "automation.event.field.event.data.dimension.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.dimension",
      "i18key": "automation.event.field.event.data.dimension.hint"
    },
    "sourceField": "dimension",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "dimension",
    "sourceTransform": "native",
    "sourceJsonPath": "dimension",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.duration",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Duration",
      "i18key": "automation.event.field.event.data.duration.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.duration",
      "i18key": "automation.event.field.event.data.duration.hint"
    },
    "sourceField": "duration",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "duration",
    "sourceTransform": "native",
    "sourceJsonPath": "duration",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.fanTicket",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Fan Ticket",
      "i18key": "automation.event.field.event.data.fanTicket.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.fanTicket",
      "i18key": "automation.event.field.event.data.fanTicket.hint"
    },
    "sourceField": "fanTicket",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "fan_ticket",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "fanTicket",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.fanTicketIconType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Fan Ticket Icon Type",
      "i18key": "automation.event.field.event.data.fanTicketIconType.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.fanTicketIconType",
      "i18key": "automation.event.field.event.data.fanTicketIconType.hint"
    },
    "sourceField": "fanTicketIconType",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "fan_ticket_icon_type",
    "sourceTransform": "native",
    "sourceJsonPath": "fanTicketIconType",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.fromRoomId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "From Room Id",
      "i18key": "automation.event.field.event.data.fromRoomId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.fromRoomId",
      "i18key": "automation.event.field.event.data.fromRoomId.hint"
    },
    "sourceField": "fromRoomId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "from_room_id",
    "sourceTransform": "native",
    "sourceJsonPath": "fromRoomId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.fromUserId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "From User Id",
      "i18key": "automation.event.field.event.data.fromUserId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.fromUserId",
      "i18key": "automation.event.field.event.data.fromUserId.hint"
    },
    "sourceField": "fromUserId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "from_user_id",
    "sourceTransform": "native",
    "sourceJsonPath": "fromUserId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.inviteType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Invite Type",
      "i18key": "automation.event.field.event.data.inviteType.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.inviteType",
      "i18key": "automation.event.field.event.data.inviteType.hint"
    },
    "sourceField": "inviteType",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "invite_type",
    "sourceTransform": "native",
    "sourceJsonPath": "inviteType",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.inviteUid",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Invite Uid",
      "i18key": "automation.event.field.event.data.inviteUid.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.inviteUid",
      "i18key": "automation.event.field.event.data.inviteUid.hint"
    },
    "sourceField": "inviteUid",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "invite_uid",
    "sourceTransform": "native",
    "sourceJsonPath": "inviteUid",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.isHistory",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Is History",
      "i18key": "automation.event.field.event.data.isHistory.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.isHistory",
      "i18key": "automation.event.field.event.data.isHistory.hint"
    },
    "sourceField": "isHistory"
  },
  {
    "path": "event.data.layout",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Layout",
      "i18key": "automation.event.field.event.data.layout.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.layout",
      "i18key": "automation.event.field.event.data.layout.hint"
    },
    "sourceField": "layout",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "layout",
    "sourceTransform": "native",
    "sourceJsonPath": "layout",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.linkedUsers",
    "tsType": "{ \"avatarUrl\": string | null; \"isModerator\": boolean | null; \"isSubscriber\": boolean | null; \"nickname\": string; \"secUid\": string; \"uniqueId\": string; \"userId\": string | null }[]",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Linked Users",
      "i18key": "automation.event.field.event.data.linkedUsers.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.linkedUsers",
      "i18key": "automation.event.field.event.data.linkedUsers.hint"
    },
    "sourceField": "linkedUsers",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "linked_users",
    "sourceTransform": "normalized-message-array",
    "sourceJsonPath": "linkedUsers",
    "sourceProtoType": "message",
    "sourceCardinality": "repeated"
  },
  {
    "path": "event.data.linkmicLayout",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Linkmic Layout",
      "i18key": "automation.event.field.event.data.linkmicLayout.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.linkmicLayout",
      "i18key": "automation.event.field.event.data.linkmicLayout.hint"
    },
    "sourceField": "linkmicLayout",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "linkmic_layout",
    "sourceTransform": "native",
    "sourceJsonPath": "linkmicLayout",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.matchType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Match Type",
      "i18key": "automation.event.field.event.data.matchType.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.matchType",
      "i18key": "automation.event.field.event.data.matchType.hint"
    },
    "sourceField": "matchType",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "match_type",
    "sourceTransform": "native",
    "sourceJsonPath": "matchType",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.messageType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Message Type",
      "i18key": "automation.event.field.event.data.messageType.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.messageType",
      "i18key": "automation.event.field.event.data.messageType.hint"
    },
    "sourceField": "messageType",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "message_type",
    "sourceTransform": "native",
    "sourceJsonPath": "messageType",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.method",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Method",
      "i18key": "automation.event.field.event.data.method.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.method",
      "i18key": "automation.event.field.event.data.method.hint"
    },
    "sourceField": "method"
  },
  {
    "path": "event.data.msgId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Msg Id",
      "i18key": "automation.event.field.event.data.msgId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.msgId",
      "i18key": "automation.event.field.event.data.msgId.hint"
    },
    "sourceField": "msgId"
  },
  {
    "path": "event.data.prompts",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Prompts",
      "i18key": "automation.event.field.event.data.prompts.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.prompts",
      "i18key": "automation.event.field.event.data.prompts.hint"
    },
    "sourceField": "prompts",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "prompts",
    "sourceTransform": "native",
    "sourceJsonPath": "prompts",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.replyPrompts",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Reply Prompts",
      "i18key": "automation.event.field.event.data.replyPrompts.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.replyPrompts",
      "i18key": "automation.event.field.event.data.replyPrompts.hint"
    },
    "sourceField": "replyPrompts",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "reply_prompts",
    "sourceTransform": "native",
    "sourceJsonPath": "replyPrompts",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.replyType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Reply Type",
      "i18key": "automation.event.field.event.data.replyType.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.replyType",
      "i18key": "automation.event.field.event.data.replyType.hint"
    },
    "sourceField": "replyType",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "reply_type",
    "sourceTransform": "native",
    "sourceJsonPath": "replyType",
    "sourceProtoType": "enum",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.rivalAnchorId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Rival Anchor Id",
      "i18key": "automation.event.field.event.data.rivalAnchorId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.rivalAnchorId",
      "i18key": "automation.event.field.event.data.rivalAnchorId.hint"
    },
    "sourceField": "rivalAnchorId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "rival_anchor_id",
    "sourceTransform": "native",
    "sourceJsonPath": "rivalAnchorId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.rivalLinkmicId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Rival Linkmic Id",
      "i18key": "automation.event.field.event.data.rivalLinkmicId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.rivalLinkmicId",
      "i18key": "automation.event.field.event.data.rivalLinkmicId.hint"
    },
    "sourceField": "rivalLinkmicId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "rival_linkmic_id",
    "sourceTransform": "native",
    "sourceJsonPath": "rivalLinkmicId",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.rivalLinkmicIdStr",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Rival Linkmic Id Str",
      "i18key": "automation.event.field.event.data.rivalLinkmicIdStr.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.rivalLinkmicIdStr",
      "i18key": "automation.event.field.event.data.rivalLinkmicIdStr.hint"
    },
    "sourceField": "rivalLinkmicIdStr",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "rival_linkmic_id_str",
    "sourceTransform": "native",
    "sourceJsonPath": "rivalLinkmicIdStr",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.scene",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Scene",
      "i18key": "automation.event.field.event.data.scene.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.scene",
      "i18key": "automation.event.field.event.data.scene.hint"
    },
    "sourceField": "scene",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "scene",
    "sourceTransform": "native",
    "sourceJsonPath": "scene",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.secApplyUid",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Sec Apply Uid",
      "i18key": "automation.event.field.event.data.secApplyUid.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.secApplyUid",
      "i18key": "automation.event.field.event.data.secApplyUid.hint"
    },
    "sourceField": "secApplyUid",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "sec_apply_uid",
    "sourceTransform": "native",
    "sourceJsonPath": "secApplyUid",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.secFromUserId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Sec From User Id",
      "i18key": "automation.event.field.event.data.secFromUserId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.secFromUserId",
      "i18key": "automation.event.field.event.data.secFromUserId.hint"
    },
    "sourceField": "secFromUserId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "sec_from_user_id",
    "sourceTransform": "native",
    "sourceJsonPath": "secFromUserId",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.secInviteUid",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Sec Invite Uid",
      "i18key": "automation.event.field.event.data.secInviteUid.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.secInviteUid",
      "i18key": "automation.event.field.event.data.secInviteUid.hint"
    },
    "sourceField": "secInviteUid",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "sec_invite_uid",
    "sourceTransform": "native",
    "sourceJsonPath": "secInviteUid",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.secToUserId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Sec To User Id",
      "i18key": "automation.event.field.event.data.secToUserId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.secToUserId",
      "i18key": "automation.event.field.event.data.secToUserId.hint"
    },
    "sourceField": "secToUserId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "sec_to_user_id",
    "sourceTransform": "native",
    "sourceJsonPath": "secToUserId",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.showPopup",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Show Popup",
      "i18key": "automation.event.field.event.data.showPopup.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.showPopup",
      "i18key": "automation.event.field.event.data.showPopup.hint"
    },
    "sourceField": "showPopup",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "show_popup",
    "sourceTransform": "native",
    "sourceJsonPath": "showPopup",
    "sourceProtoType": "bool",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.startTime",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Start Time",
      "i18key": "automation.event.field.event.data.startTime.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.startTime",
      "i18key": "automation.event.field.event.data.startTime.hint"
    },
    "sourceField": "startTime",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "start_time",
    "sourceTransform": "native",
    "sourceJsonPath": "startTime",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.startTimeMs",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Start Time Ms",
      "i18key": "automation.event.field.event.data.startTimeMs.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.startTimeMs",
      "i18key": "automation.event.field.event.data.startTimeMs.hint"
    },
    "sourceField": "startTimeMs",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "start_time_ms",
    "sourceTransform": "native",
    "sourceJsonPath": "startTimeMs",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.subType",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Sub Type",
      "i18key": "automation.event.field.event.data.subType.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.subType",
      "i18key": "automation.event.field.event.data.subType.hint"
    },
    "sourceField": "subType",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "sub_type",
    "sourceTransform": "native",
    "sourceJsonPath": "subType",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.theme",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Theme",
      "i18key": "automation.event.field.event.data.theme.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.theme",
      "i18key": "automation.event.field.event.data.theme.hint"
    },
    "sourceField": "theme",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "theme",
    "sourceTransform": "native",
    "sourceJsonPath": "theme",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.tips",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Tips",
      "i18key": "automation.event.field.event.data.tips.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.tips",
      "i18key": "automation.event.field.event.data.tips.hint"
    },
    "sourceField": "tips",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "tips",
    "sourceTransform": "native",
    "sourceJsonPath": "tips",
    "sourceProtoType": "string",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.toUserId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "To User Id",
      "i18key": "automation.event.field.event.data.toUserId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.toUserId",
      "i18key": "automation.event.field.event.data.toUserId.hint"
    },
    "sourceField": "toUserId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "to_user_id",
    "sourceTransform": "native",
    "sourceJsonPath": "toUserId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.totalLinkmicFanTicket",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Total Linkmic Fan Ticket",
      "i18key": "automation.event.field.event.data.totalLinkmicFanTicket.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.totalLinkmicFanTicket",
      "i18key": "automation.event.field.event.data.totalLinkmicFanTicket.hint"
    },
    "sourceField": "totalLinkmicFanTicket",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "total_linkmic_fan_ticket",
    "sourceTransform": "normalized-unsigned",
    "sourceJsonPath": "totalLinkmicFanTicket",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.userId",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "User Id",
      "i18key": "automation.event.field.event.data.userId.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.userId",
      "i18key": "automation.event.field.event.data.userId.hint"
    },
    "sourceField": "userId",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "user_id",
    "sourceTransform": "native",
    "sourceJsonPath": "userId",
    "sourceProtoType": "int64",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.vendor",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Vendor",
      "i18key": "automation.event.field.event.data.vendor.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.vendor",
      "i18key": "automation.event.field.event.data.vendor.hint"
    },
    "sourceField": "vendor",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "vendor",
    "sourceTransform": "native",
    "sourceJsonPath": "vendor",
    "sourceProtoType": "int32",
    "sourceCardinality": "optional"
  },
  {
    "path": "event.data.win",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": false,
    "label": {
      "default": "Win",
      "i18key": "automation.event.field.event.data.win.label"
    },
    "hint": {
      "default": "LinkMicAutomationData.win",
      "i18key": "automation.event.field.event.data.win.hint"
    },
    "sourceField": "win",
    "sourceMethod": "WebcastLinkMicMethod",
    "sourcePath": "win",
    "sourceTransform": "native",
    "sourceJsonPath": "win",
    "sourceProtoType": "bool",
    "sourceCardinality": "optional"
  }
] as const;

const DATA_FIELDS_POINTS_AWARDED_AUTOMATION_DATA = [
  {
    "path": "event.data.currencyName",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Currency Name",
      "i18key": "automation.event.field.event.data.currencyName.label"
    },
    "hint": {
      "default": "PointsAwardedAutomationData.currencyName",
      "i18key": "automation.event.field.event.data.currencyName.hint"
    },
    "sourceField": "currencyName"
  },
  {
    "path": "event.data.delta",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Delta",
      "i18key": "automation.event.field.event.data.delta.label"
    },
    "hint": {
      "default": "PointsAwardedAutomationData.delta",
      "i18key": "automation.event.field.event.data.delta.hint"
    },
    "sourceField": "delta"
  },
  {
    "path": "event.data.level",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Level",
      "i18key": "automation.event.field.event.data.level.label"
    },
    "hint": {
      "default": "PointsAwardedAutomationData.level",
      "i18key": "automation.event.field.event.data.level.hint"
    },
    "sourceField": "level"
  },
  {
    "path": "event.data.reason",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Reason",
      "i18key": "automation.event.field.event.data.reason.label"
    },
    "hint": {
      "default": "PointsAwardedAutomationData.reason",
      "i18key": "automation.event.field.event.data.reason.hint"
    },
    "sourceField": "reason"
  },
  {
    "path": "event.data.totalPoints",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Total Points",
      "i18key": "automation.event.field.event.data.totalPoints.label"
    },
    "hint": {
      "default": "PointsAwardedAutomationData.totalPoints",
      "i18key": "automation.event.field.event.data.totalPoints.hint"
    },
    "sourceField": "totalPoints"
  },
  {
    "path": "event.data.uniqueId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Unique Id",
      "i18key": "automation.event.field.event.data.uniqueId.label"
    },
    "hint": {
      "default": "PointsAwardedAutomationData.uniqueId",
      "i18key": "automation.event.field.event.data.uniqueId.hint"
    },
    "sourceField": "uniqueId"
  }
] as const;

const DATA_FIELDS_PLUGIN_EMIT_AUTOMATION_DATA = [
  {
    "path": "event.data.depth",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Depth",
      "i18key": "automation.event.field.event.data.depth.label"
    },
    "hint": {
      "default": "PluginEmitAutomationData.depth",
      "i18key": "automation.event.field.event.data.depth.hint"
    },
    "sourceField": "depth"
  },
  {
    "path": "event.data.emitType",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Emit Type",
      "i18key": "automation.event.field.event.data.emitType.label"
    },
    "hint": {
      "default": "PluginEmitAutomationData.emitType",
      "i18key": "automation.event.field.event.data.emitType.hint"
    },
    "sourceField": "emitType"
  },
  {
    "path": "event.data.payload",
    "tsType": "JsonValue",
    "kind": "unknown",
    "optional": false,
    "label": {
      "default": "Payload",
      "i18key": "automation.event.field.event.data.payload.label"
    },
    "hint": {
      "default": "PluginEmitAutomationData.payload",
      "i18key": "automation.event.field.event.data.payload.hint"
    },
    "sourceField": "payload"
  }
] as const;

const DATA_FIELDS_COMPETITION_AUTOMATION_DATA = [
  {
    "path": "event.data.actionId",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Action Id",
      "i18key": "automation.event.field.event.data.actionId.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.actionId",
      "i18key": "automation.event.field.event.data.actionId.hint"
    },
    "sourceField": "actionId"
  },
  {
    "path": "event.data.actionStatus",
    "tsType": "\"pending\" | \"running\" | \"completed\" | \"failed\" | \"uncertain\" | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Action Status",
      "i18key": "automation.event.field.event.data.actionStatus.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.actionStatus",
      "i18key": "automation.event.field.event.data.actionStatus.hint"
    },
    "sourceField": "actionStatus"
  },
  {
    "path": "event.data.competitionId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Competition Id",
      "i18key": "automation.event.field.event.data.competitionId.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.competitionId",
      "i18key": "automation.event.field.event.data.competitionId.hint"
    },
    "sourceField": "competitionId"
  },
  {
    "path": "event.data.creatorId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Creator Id",
      "i18key": "automation.event.field.event.data.creatorId.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.creatorId",
      "i18key": "automation.event.field.event.data.creatorId.hint"
    },
    "sourceField": "creatorId"
  },
  {
    "path": "event.data.generation",
    "tsType": "number",
    "kind": "number",
    "optional": false,
    "label": {
      "default": "Generation",
      "i18key": "automation.event.field.event.data.generation.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.generation",
      "i18key": "automation.event.field.event.data.generation.hint"
    },
    "sourceField": "generation"
  },
  {
    "path": "event.data.optionId",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Option Id",
      "i18key": "automation.event.field.event.data.optionId.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.optionId",
      "i18key": "automation.event.field.event.data.optionId.hint"
    },
    "sourceField": "optionId"
  },
  {
    "path": "event.data.rankingId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Ranking Id",
      "i18key": "automation.event.field.event.data.rankingId.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.rankingId",
      "i18key": "automation.event.field.event.data.rankingId.hint"
    },
    "sourceField": "rankingId"
  },
  {
    "path": "event.data.roomId",
    "tsType": "string",
    "kind": "string",
    "optional": false,
    "label": {
      "default": "Room Id",
      "i18key": "automation.event.field.event.data.roomId.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.roomId",
      "i18key": "automation.event.field.event.data.roomId.hint"
    },
    "sourceField": "roomId"
  },
  {
    "path": "event.data.selectionId",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Selection Id",
      "i18key": "automation.event.field.event.data.selectionId.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.selectionId",
      "i18key": "automation.event.field.event.data.selectionId.hint"
    },
    "sourceField": "selectionId"
  },
  {
    "path": "event.data.selectionMode",
    "tsType": "\"highest_score\" | \"uniform_random\" | \"weighted_random\" | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Selection Mode",
      "i18key": "automation.event.field.event.data.selectionMode.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.selectionMode",
      "i18key": "automation.event.field.event.data.selectionMode.hint"
    },
    "sourceField": "selectionMode"
  },
  {
    "path": "event.data.winnerId",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Winner Id",
      "i18key": "automation.event.field.event.data.winnerId.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.winnerId",
      "i18key": "automation.event.field.event.data.winnerId.hint"
    },
    "sourceField": "winnerId"
  },
  {
    "path": "event.data.winnerScore",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Winner Score",
      "i18key": "automation.event.field.event.data.winnerScore.label"
    },
    "hint": {
      "default": "CompetitionAutomationData.winnerScore",
      "i18key": "automation.event.field.event.data.winnerScore.hint"
    },
    "sourceField": "winnerScore"
  }
] as const;

const INTEL_FIELDS_CHAT = [
  {
    "path": "event.intel.comment.casefolded",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Casefolded",
      "i18key": "automation.event.field.event.intel.comment.casefolded.label"
    },
    "hint": {
      "default": "EventIntel.comment.casefolded",
      "i18key": "automation.event.field.event.intel.comment.casefolded.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.allCaps",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "All Caps",
      "i18key": "automation.event.field.event.intel.comment.composition.allCaps.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.allCaps",
      "i18key": "automation.event.field.event.intel.comment.composition.allCaps.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.digits",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Digits",
      "i18key": "automation.event.field.event.intel.comment.composition.digits.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.digits",
      "i18key": "automation.event.field.event.intel.comment.composition.digits.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.elongated",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Elongated",
      "i18key": "automation.event.field.event.intel.comment.composition.elongated.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.elongated",
      "i18key": "automation.event.field.event.intel.comment.composition.elongated.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.emojiCount",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Emoji Count",
      "i18key": "automation.event.field.event.intel.comment.composition.emojiCount.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.emojiCount",
      "i18key": "automation.event.field.event.intel.comment.composition.emojiCount.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.emojiOnly",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Emoji Only",
      "i18key": "automation.event.field.event.intel.comment.composition.emojiOnly.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.emojiOnly",
      "i18key": "automation.event.field.event.intel.comment.composition.emojiOnly.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.emojiRatio",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Emoji Ratio",
      "i18key": "automation.event.field.event.intel.comment.composition.emojiRatio.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.emojiRatio",
      "i18key": "automation.event.field.event.intel.comment.composition.emojiRatio.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.letters",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Letters",
      "i18key": "automation.event.field.event.intel.comment.composition.letters.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.letters",
      "i18key": "automation.event.field.event.intel.comment.composition.letters.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.mentions",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Mentions",
      "i18key": "automation.event.field.event.intel.comment.composition.mentions.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.mentions",
      "i18key": "automation.event.field.event.intel.comment.composition.mentions.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.repetitionScore",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Repetition Score",
      "i18key": "automation.event.field.event.intel.comment.composition.repetitionScore.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.repetitionScore",
      "i18key": "automation.event.field.event.intel.comment.composition.repetitionScore.hint"
    }
  },
  {
    "path": "event.intel.comment.composition.urls",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Urls",
      "i18key": "automation.event.field.event.intel.comment.composition.urls.label"
    },
    "hint": {
      "default": "EventIntel.comment.composition.urls",
      "i18key": "automation.event.field.event.intel.comment.composition.urls.hint"
    }
  },
  {
    "path": "event.intel.comment.language.candidates",
    "tsType": "JsonValue[] | null",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Candidates",
      "i18key": "automation.event.field.event.intel.comment.language.candidates.label"
    },
    "hint": {
      "default": "EventIntel.comment.language.candidates",
      "i18key": "automation.event.field.event.intel.comment.language.candidates.hint"
    }
  },
  {
    "path": "event.intel.comment.language.confidence",
    "tsType": "number",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.comment.language.confidence.label"
    },
    "hint": {
      "default": "EventIntel.comment.language.confidence",
      "i18key": "automation.event.field.event.intel.comment.language.confidence.hint"
    }
  },
  {
    "path": "event.intel.comment.language.top",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Top",
      "i18key": "automation.event.field.event.intel.comment.language.top.label"
    },
    "hint": {
      "default": "EventIntel.comment.language.top",
      "i18key": "automation.event.field.event.intel.comment.language.top.hint"
    }
  },
  {
    "path": "event.intel.comment.nfc",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Nfc",
      "i18key": "automation.event.field.event.intel.comment.nfc.label"
    },
    "hint": {
      "default": "EventIntel.comment.nfc",
      "i18key": "automation.event.field.event.intel.comment.nfc.hint"
    }
  },
  {
    "path": "event.intel.comment.nfkc",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Nfkc",
      "i18key": "automation.event.field.event.intel.comment.nfkc.label"
    },
    "hint": {
      "default": "EventIntel.comment.nfkc",
      "i18key": "automation.event.field.event.intel.comment.nfkc.hint"
    }
  },
  {
    "path": "event.intel.comment.normalized",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Normalized",
      "i18key": "automation.event.field.event.intel.comment.normalized.label"
    },
    "hint": {
      "default": "EventIntel.comment.normalized",
      "i18key": "automation.event.field.event.intel.comment.normalized.hint"
    }
  },
  {
    "path": "event.intel.comment.obfuscation.confusables",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Confusables",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.confusables.label"
    },
    "hint": {
      "default": "EventIntel.comment.obfuscation.confusables",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.confusables.hint"
    }
  },
  {
    "path": "event.intel.comment.obfuscation.detected",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Detected",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.detected.label"
    },
    "hint": {
      "default": "EventIntel.comment.obfuscation.detected",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.detected.hint"
    }
  },
  {
    "path": "event.intel.comment.obfuscation.flags",
    "tsType": "JsonValue[] | null",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Flags",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.flags.label"
    },
    "hint": {
      "default": "EventIntel.comment.obfuscation.flags",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.flags.hint"
    }
  },
  {
    "path": "event.intel.comment.obfuscation.leetspeak",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Leetspeak",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.leetspeak.label"
    },
    "hint": {
      "default": "EventIntel.comment.obfuscation.leetspeak",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.leetspeak.hint"
    }
  },
  {
    "path": "event.intel.comment.obfuscation.mixedScripts",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Mixed Scripts",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.mixedScripts.label"
    },
    "hint": {
      "default": "EventIntel.comment.obfuscation.mixedScripts",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.mixedScripts.hint"
    }
  },
  {
    "path": "event.intel.comment.obfuscation.punctuationFlood",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Punctuation Flood",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.punctuationFlood.label"
    },
    "hint": {
      "default": "EventIntel.comment.obfuscation.punctuationFlood",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.punctuationFlood.hint"
    }
  },
  {
    "path": "event.intel.comment.obfuscation.repetition",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Repetition",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.repetition.label"
    },
    "hint": {
      "default": "EventIntel.comment.obfuscation.repetition",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.repetition.hint"
    }
  },
  {
    "path": "event.intel.comment.obfuscation.score",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Score",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.score.label"
    },
    "hint": {
      "default": "EventIntel.comment.obfuscation.score",
      "i18key": "automation.event.field.event.intel.comment.obfuscation.score.hint"
    }
  },
  {
    "path": "event.intel.comment.rebus.candidate",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Candidate",
      "i18key": "automation.event.field.event.intel.comment.rebus.candidate.label"
    },
    "hint": {
      "default": "EventIntel.comment.rebus.candidate",
      "i18key": "automation.event.field.event.intel.comment.rebus.candidate.hint"
    }
  },
  {
    "path": "event.intel.comment.rebus.confidence",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.comment.rebus.confidence.label"
    },
    "hint": {
      "default": "EventIntel.comment.rebus.confidence",
      "i18key": "automation.event.field.event.intel.comment.rebus.confidence.hint"
    }
  },
  {
    "path": "event.intel.comment.rebus.score",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Score",
      "i18key": "automation.event.field.event.intel.comment.rebus.score.label"
    },
    "hint": {
      "default": "EventIntel.comment.rebus.score",
      "i18key": "automation.event.field.event.intel.comment.rebus.score.hint"
    }
  },
  {
    "path": "event.intel.comment.rebus.strong",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Strong",
      "i18key": "automation.event.field.event.intel.comment.rebus.strong.label"
    },
    "hint": {
      "default": "EventIntel.comment.rebus.strong",
      "i18key": "automation.event.field.event.intel.comment.rebus.strong.hint"
    }
  },
  {
    "path": "event.intel.comment.spam.calibrated",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Calibrated",
      "i18key": "automation.event.field.event.intel.comment.spam.calibrated.label"
    },
    "hint": {
      "default": "EventIntel.comment.spam.calibrated",
      "i18key": "automation.event.field.event.intel.comment.spam.calibrated.hint"
    }
  },
  {
    "path": "event.intel.comment.spam.model",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Model",
      "i18key": "automation.event.field.event.intel.comment.spam.model.label"
    },
    "hint": {
      "default": "EventIntel.comment.spam.model",
      "i18key": "automation.event.field.event.intel.comment.spam.model.hint"
    }
  },
  {
    "path": "event.intel.comment.spam.reasons",
    "tsType": "JsonValue[] | null",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Reasons",
      "i18key": "automation.event.field.event.intel.comment.spam.reasons.label"
    },
    "hint": {
      "default": "EventIntel.comment.spam.reasons",
      "i18key": "automation.event.field.event.intel.comment.spam.reasons.hint"
    }
  },
  {
    "path": "event.intel.comment.spam.score",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Score",
      "i18key": "automation.event.field.event.intel.comment.spam.score.label"
    },
    "hint": {
      "default": "EventIntel.comment.spam.score",
      "i18key": "automation.event.field.event.intel.comment.spam.score.hint"
    }
  },
  {
    "path": "event.intel.comment.truncated",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Truncated",
      "i18key": "automation.event.field.event.intel.comment.truncated.label"
    },
    "hint": {
      "default": "EventIntel.comment.truncated",
      "i18key": "automation.event.field.event.intel.comment.truncated.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.confidence",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.comment.tts.confidence.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.confidence",
      "i18key": "automation.event.field.event.intel.comment.tts.confidence.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.language",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Language",
      "i18key": "automation.event.field.event.intel.comment.tts.language.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.language",
      "i18key": "automation.event.field.event.intel.comment.tts.language.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.pronunciation.confidence",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.comment.tts.pronunciation.confidence.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.pronunciation.confidence",
      "i18key": "automation.event.field.event.intel.comment.tts.pronunciation.confidence.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.pronunciation.dialect",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Dialect",
      "i18key": "automation.event.field.event.intel.comment.tts.pronunciation.dialect.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.pronunciation.dialect",
      "i18key": "automation.event.field.event.intel.comment.tts.pronunciation.dialect.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.pronunciation.ipa",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Ipa",
      "i18key": "automation.event.field.event.intel.comment.tts.pronunciation.ipa.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.pronunciation.ipa",
      "i18key": "automation.event.field.event.intel.comment.tts.pronunciation.ipa.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.pronunciation.language",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Language",
      "i18key": "automation.event.field.event.intel.comment.tts.pronunciation.language.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.pronunciation.language",
      "i18key": "automation.event.field.event.intel.comment.tts.pronunciation.language.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.reason",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Reason",
      "i18key": "automation.event.field.event.intel.comment.tts.reason.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.reason",
      "i18key": "automation.event.field.event.intel.comment.tts.reason.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.source",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Source",
      "i18key": "automation.event.field.event.intel.comment.tts.source.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.source",
      "i18key": "automation.event.field.event.intel.comment.tts.source.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.speak",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Speak",
      "i18key": "automation.event.field.event.intel.comment.tts.speak.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.speak",
      "i18key": "automation.event.field.event.intel.comment.tts.speak.hint"
    }
  },
  {
    "path": "event.intel.comment.tts.text",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Text",
      "i18key": "automation.event.field.event.intel.comment.tts.text.label"
    },
    "hint": {
      "default": "EventIntel.comment.tts.text",
      "i18key": "automation.event.field.event.intel.comment.tts.text.hint"
    }
  },
  {
    "path": "event.intel.comment.unicode.bidirectional",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Bidirectional",
      "i18key": "automation.event.field.event.intel.comment.unicode.bidirectional.label"
    },
    "hint": {
      "default": "EventIntel.comment.unicode.bidirectional",
      "i18key": "automation.event.field.event.intel.comment.unicode.bidirectional.hint"
    }
  },
  {
    "path": "event.intel.comment.unicode.confusables",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confusables",
      "i18key": "automation.event.field.event.intel.comment.unicode.confusables.label"
    },
    "hint": {
      "default": "EventIntel.comment.unicode.confusables",
      "i18key": "automation.event.field.event.intel.comment.unicode.confusables.hint"
    }
  },
  {
    "path": "event.intel.comment.unicode.invisible",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Invisible",
      "i18key": "automation.event.field.event.intel.comment.unicode.invisible.label"
    },
    "hint": {
      "default": "EventIntel.comment.unicode.invisible",
      "i18key": "automation.event.field.event.intel.comment.unicode.invisible.hint"
    }
  },
  {
    "path": "event.intel.comment.unicode.mixedScripts",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Mixed Scripts",
      "i18key": "automation.event.field.event.intel.comment.unicode.mixedScripts.label"
    },
    "hint": {
      "default": "EventIntel.comment.unicode.mixedScripts",
      "i18key": "automation.event.field.event.intel.comment.unicode.mixedScripts.hint"
    }
  },
  {
    "path": "event.intel.comment.unicode.score",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Score",
      "i18key": "automation.event.field.event.intel.comment.unicode.score.label"
    },
    "hint": {
      "default": "EventIntel.comment.unicode.score",
      "i18key": "automation.event.field.event.intel.comment.unicode.score.hint"
    }
  },
  {
    "path": "event.intel.comment.unicode.suspicious",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Suspicious",
      "i18key": "automation.event.field.event.intel.comment.unicode.suspicious.label"
    },
    "hint": {
      "default": "EventIntel.comment.unicode.suspicious",
      "i18key": "automation.event.field.event.intel.comment.unicode.suspicious.hint"
    }
  },
  {
    "path": "event.intel.decisions",
    "tsType": "{ \"action\": string | string | string | string | string; \"confidence\": number | null; \"decider\": { \"id\": string; \"kind\": string }; \"evidenceRefs\": string[]; \"policy\": { \"id\": string; \"revision\": number | null } | null; \"reasons\": string[]; \"schemaVersion\": number; \"status\": string | string | string | string | string; \"targets\": string | string | string | string[] }[]",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Decisions",
      "i18key": "automation.event.field.event.intel.decisions.label"
    },
    "hint": {
      "default": "EventIntel.decisions",
      "i18key": "automation.event.field.event.intel.decisions.hint"
    }
  },
  {
    "path": "event.intel.processing.status",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Status",
      "i18key": "automation.event.field.event.intel.processing.status.label"
    },
    "hint": {
      "default": "EventIntel.processing.status",
      "i18key": "automation.event.field.event.intel.processing.status.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.language.candidates",
    "tsType": "JsonValue[] | null",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Candidates",
      "i18key": "automation.event.field.event.intel.user.nickname.language.candidates.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.language.candidates",
      "i18key": "automation.event.field.event.intel.user.nickname.language.candidates.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.language.confidence",
    "tsType": "number",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.language.confidence.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.language.confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.language.confidence.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.language.top",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Top",
      "i18key": "automation.event.field.event.intel.user.nickname.language.top.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.language.top",
      "i18key": "automation.event.field.event.intel.user.nickname.language.top.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.normalized",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Normalized",
      "i18key": "automation.event.field.event.intel.user.nickname.normalized.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.normalized",
      "i18key": "automation.event.field.event.intel.user.nickname.normalized.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.confidence",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.confidence.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.confidence.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.language",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Language",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.language.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.language",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.language.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.pronunciation.confidence",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.confidence.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.pronunciation.confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.confidence.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.pronunciation.dialect",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Dialect",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.dialect.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.pronunciation.dialect",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.dialect.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.pronunciation.ipa",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Ipa",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.ipa.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.pronunciation.ipa",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.ipa.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.pronunciation.language",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Language",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.language.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.pronunciation.language",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.language.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.reason",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Reason",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.reason.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.reason",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.reason.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.source",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Source",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.source.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.source",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.source.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.speak",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Speak",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.speak.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.speak",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.speak.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.text",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Text",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.text.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.text",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.text.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.allCaps",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "All Caps",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.allCaps.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.allCaps",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.allCaps.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.digits",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Digits",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.digits.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.digits",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.digits.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.elongated",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Elongated",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.elongated.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.elongated",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.elongated.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.emojiCount",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Emoji Count",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.emojiCount.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.emojiCount",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.emojiCount.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.emojiOnly",
    "tsType": "boolean | null",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Emoji Only",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.emojiOnly.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.emojiOnly",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.emojiOnly.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.emojiRatio",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Emoji Ratio",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.emojiRatio.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.emojiRatio",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.emojiRatio.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.letters",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Letters",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.letters.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.letters",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.letters.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.mentions",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Mentions",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.mentions.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.mentions",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.mentions.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.repetitionScore",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Repetition Score",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.repetitionScore.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.repetitionScore",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.repetitionScore.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.composition.urls",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Urls",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.urls.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.composition.urls",
      "i18key": "automation.event.field.event.intel.user.uniqueId.composition.urls.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.language.candidates",
    "tsType": "JsonValue[] | null",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Candidates",
      "i18key": "automation.event.field.event.intel.user.uniqueId.language.candidates.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.language.candidates",
      "i18key": "automation.event.field.event.intel.user.uniqueId.language.candidates.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.language.confidence",
    "tsType": "number",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.user.uniqueId.language.confidence.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.language.confidence",
      "i18key": "automation.event.field.event.intel.user.uniqueId.language.confidence.hint"
    }
  },
  {
    "path": "event.intel.user.uniqueId.language.top",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Top",
      "i18key": "automation.event.field.event.intel.user.uniqueId.language.top.label"
    },
    "hint": {
      "default": "EventIntel.user.uniqueId.language.top",
      "i18key": "automation.event.field.event.intel.user.uniqueId.language.top.hint"
    }
  }
] as const;

const INTEL_FIELDS_USER = [
  {
    "path": "event.intel.user.nickname.language.candidates",
    "tsType": "JsonValue[] | null",
    "kind": "array",
    "optional": true,
    "label": {
      "default": "Candidates",
      "i18key": "automation.event.field.event.intel.user.nickname.language.candidates.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.language.candidates",
      "i18key": "automation.event.field.event.intel.user.nickname.language.candidates.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.language.confidence",
    "tsType": "number",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.language.confidence.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.language.confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.language.confidence.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.language.top",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Top",
      "i18key": "automation.event.field.event.intel.user.nickname.language.top.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.language.top",
      "i18key": "automation.event.field.event.intel.user.nickname.language.top.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.normalized",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Normalized",
      "i18key": "automation.event.field.event.intel.user.nickname.normalized.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.normalized",
      "i18key": "automation.event.field.event.intel.user.nickname.normalized.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.confidence",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.confidence.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.confidence.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.language",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Language",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.language.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.language",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.language.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.pronunciation.confidence",
    "tsType": "number | null",
    "kind": "number",
    "optional": true,
    "label": {
      "default": "Confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.confidence.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.pronunciation.confidence",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.confidence.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.pronunciation.dialect",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Dialect",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.dialect.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.pronunciation.dialect",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.dialect.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.pronunciation.ipa",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Ipa",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.ipa.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.pronunciation.ipa",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.ipa.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.pronunciation.language",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Language",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.language.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.pronunciation.language",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.pronunciation.language.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.reason",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Reason",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.reason.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.reason",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.reason.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.source",
    "tsType": "string | null",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Source",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.source.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.source",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.source.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.speak",
    "tsType": "boolean",
    "kind": "boolean",
    "optional": true,
    "label": {
      "default": "Speak",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.speak.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.speak",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.speak.hint"
    }
  },
  {
    "path": "event.intel.user.nickname.tts.text",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Text",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.text.label"
    },
    "hint": {
      "default": "EventIntel.user.nickname.tts.text",
      "i18key": "automation.event.field.event.intel.user.nickname.tts.text.hint"
    }
  },
  {
    "path": "event.intel.processing.status",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Status",
      "i18key": "automation.event.field.event.intel.processing.status.label"
    },
    "hint": {
      "default": "EventIntel.processing.status",
      "i18key": "automation.event.field.event.intel.processing.status.hint"
    }
  }
] as const;

const INTEL_FIELDS_PROCESSING = [
  {
    "path": "event.intel.processing.status",
    "tsType": "string",
    "kind": "string",
    "optional": true,
    "label": {
      "default": "Status",
      "i18key": "automation.event.field.event.intel.processing.status.label"
    },
    "hint": {
      "default": "EventIntel.processing.status",
      "i18key": "automation.event.field.event.intel.processing.status.hint"
    }
  }
] as const;

const INTEL_SAMPLE_CHAT = {
  "comment": {
    "casefolded": "sample",
    "composition": {
      "allCaps": false,
      "digits": 1,
      "elongated": false,
      "emojiCount": 1,
      "emojiOnly": false,
      "emojiRatio": 1,
      "letters": 1,
      "mentions": 1,
      "repetitionScore": 1,
      "urls": 1
    },
    "language": {
      "candidates": [],
      "confidence": 0.9,
      "top": "en"
    },
    "nfc": "sample",
    "nfkc": "sample",
    "normalized": "hello there",
    "obfuscation": {
      "confusables": false,
      "detected": false,
      "flags": [],
      "leetspeak": false,
      "mixedScripts": false,
      "punctuationFlood": false,
      "repetition": false,
      "score": 1
    },
    "rebus": {
      "candidate": "sample",
      "confidence": 1,
      "score": 1,
      "strong": false
    },
    "spam": {
      "calibrated": false,
      "model": "sample",
      "reasons": [],
      "score": 0.04,
      "detected": false
    },
    "truncated": false,
    "tts": {
      "confidence": 0.9,
      "language": "en",
      "pronunciation": {
        "confidence": 1,
        "dialect": "sample",
        "ipa": "sample",
        "language": "sample"
      },
      "reason": "sample",
      "source": "sample",
      "speak": false,
      "text": "hello there"
    },
    "unicode": {
      "bidirectional": 1,
      "confusables": 1,
      "invisible": 1,
      "mixedScripts": false,
      "score": 1,
      "suspicious": false
    }
  },
  "decisions": [],
  "processing": {
    "status": "sample"
  },
  "providers": {},
  "user": {
    "nickname": {
      "language": {
        "candidates": [],
        "confidence": 1,
        "top": "sample"
      },
      "normalized": "Viewer Demo",
      "tts": {
        "confidence": 1,
        "language": "sample",
        "pronunciation": {
          "confidence": 1,
          "dialect": "sample",
          "ipa": "sample",
          "language": "sample"
        },
        "reason": "sample",
        "source": "sample",
        "speak": false,
        "text": "Viewer Demo"
      }
    },
    "uniqueId": {
      "composition": {
        "allCaps": false,
        "digits": 1,
        "elongated": false,
        "emojiCount": 1,
        "emojiOnly": false,
        "emojiRatio": 1,
        "letters": 1,
        "mentions": 1,
        "repetitionScore": 1,
        "urls": 1
      },
      "language": {
        "candidates": [],
        "confidence": 1,
        "top": "sample"
      }
    }
  }
} as const;

const INTEL_SAMPLE_DEFAULT = {
  "comment": {
    "casefolded": "sample",
    "composition": {
      "allCaps": false,
      "digits": 1,
      "elongated": false,
      "emojiCount": 1,
      "emojiOnly": false,
      "emojiRatio": 1,
      "letters": 1,
      "mentions": 1,
      "repetitionScore": 1,
      "urls": 1
    },
    "language": {
      "candidates": [],
      "confidence": 1,
      "top": "sample"
    },
    "nfc": "sample",
    "nfkc": "sample",
    "normalized": "sample",
    "obfuscation": {
      "confusables": false,
      "detected": false,
      "flags": [],
      "leetspeak": false,
      "mixedScripts": false,
      "punctuationFlood": false,
      "repetition": false,
      "score": 1
    },
    "rebus": {
      "candidate": "sample",
      "confidence": 1,
      "score": 1,
      "strong": false
    },
    "spam": {
      "calibrated": false,
      "model": "sample",
      "reasons": [],
      "score": 1
    },
    "truncated": false,
    "tts": {
      "confidence": 1,
      "language": "sample",
      "pronunciation": {
        "confidence": 1,
        "dialect": "sample",
        "ipa": "sample",
        "language": "sample"
      },
      "reason": "sample",
      "source": "sample",
      "speak": false,
      "text": "sample"
    },
    "unicode": {
      "bidirectional": 1,
      "confusables": 1,
      "invisible": 1,
      "mixedScripts": false,
      "score": 1,
      "suspicious": false
    }
  },
  "decisions": [],
  "processing": {
    "status": "sample"
  },
  "providers": {},
  "user": {
    "nickname": {
      "language": {
        "candidates": [],
        "confidence": 1,
        "top": "sample"
      },
      "normalized": "sample",
      "tts": {
        "confidence": 1,
        "language": "sample",
        "pronunciation": {
          "confidence": 1,
          "dialect": "sample",
          "ipa": "sample",
          "language": "sample"
        },
        "reason": "sample",
        "source": "sample",
        "speak": false,
        "text": "sample"
      }
    },
    "uniqueId": {
      "composition": {
        "allCaps": false,
        "digits": 1,
        "elongated": false,
        "emojiCount": 1,
        "emojiOnly": false,
        "emojiRatio": 1,
        "letters": 1,
        "mentions": 1,
        "repetitionScore": 1,
        "urls": 1
      },
      "language": {
        "candidates": [],
        "confidence": 1,
        "top": "sample"
      }
    }
  }
} as const;

export const GENERATED_EVENT_REGISTRY = {
  "version": 9,
  "generatedBy": "tiktools-core automation contracts",
  "generatedFrom": [
    "crates/tiktools-contracts/src",
    "src/automation/contracts/generated/automation-events.schema.json"
  ],
  "events": {
    "tiktok.chat": {
      "dataInterface": "ChatAutomationData",
      "sourceInterface": "WebcastChatMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.chat",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "args": "sample",
          "command": "sample",
          "comment": "Hello there",
          "emotes": [],
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "prefix": "sample"
        },
        "intel": INTEL_SAMPLE_CHAT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_CHAT_AUTOMATION_DATA, ...INTEL_FIELDS_CHAT]
    },
    "tiktok.emote_chat": {
      "dataInterface": "EmoteChatAutomationData",
      "sourceInterface": "WebcastEmoteChatMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.emote_chat",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "emotes": [],
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_EMOTE_CHAT_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.gift": {
      "dataInterface": "GiftAutomationData",
      "sourceInterface": "WebcastGiftMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.gift",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "aggregation": {
            "cumulative": 1,
            "diamonds": 1,
            "increment": 1
          },
          "comboCount": 1,
          "diamondCount": 1,
          "giftIconUrl": "sample",
          "giftId": "5655",
          "giftName": "Rose",
          "groupId": "sample",
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "repeatCount": 1,
          "repeatEnd": false,
          "streakable": false
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_GIFT_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.like": {
      "dataInterface": "LikeAutomationData",
      "sourceInterface": "WebcastLikeMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.like",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "aggregation": {
            "global": {
              "previous": 1,
              "total": 1
            },
            "user": {
              "previous": 1,
              "total": 1
            }
          },
          "count": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "total": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_LIKE_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.follow": {
      "dataInterface": "SocialAutomationData",
      "sourceInterface": "WebcastSocialMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.follow",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "action": 1,
          "followCount": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "shareCount": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_SOCIAL_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.share": {
      "dataInterface": "SocialAutomationData",
      "sourceInterface": "WebcastSocialMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.share",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "action": 3,
          "followCount": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "shareCount": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_SOCIAL_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.repost": {
      "dataInterface": "SocialAutomationData",
      "sourceInterface": "WebcastSocialMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.repost",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "action": 4,
          "followCount": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "shareCount": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_SOCIAL_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.join": {
      "dataInterface": "MemberAutomationData",
      "sourceInterface": "WebcastMemberMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.join",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "action": 0,
          "isHistory": false,
          "memberCount": 1,
          "method": "WebcastSampleMessage",
          "msgId": "1"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_MEMBER_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.social": {
      "dataInterface": "SocialAutomationData",
      "sourceInterface": "WebcastSocialMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.social",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "action": 0,
          "followCount": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "shareCount": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_SOCIAL_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.room_stats": {
      "dataInterface": "RoomStatsAutomationData",
      "sourceInterface": "WebcastRoomUserSeqMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.room_stats",
        "timestamp": 0,
        "data": {
          "anonymous": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "popularity": 1,
          "totalUsers": 1,
          "viewers": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_ROOM_STATS_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "tiktok.connected": {
      "dataInterface": "ConnectionAutomationData",
      "sourceInterface": "ConnectionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.connected",
        "timestamp": 0,
        "data": {
          "roomId": "sample",
          "uniqueId": "sample"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_CONNECTION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "tiktok.disconnected": {
      "dataInterface": "ConnectionAutomationData",
      "sourceInterface": "ConnectionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.disconnected",
        "timestamp": 0,
        "data": {
          "roomId": "sample",
          "uniqueId": "sample"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_CONNECTION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "tiktok.subscribe": {
      "dataInterface": "SubscribeAutomationData",
      "sourceInterface": "WebcastSubNotifyMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.subscribe",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "exhibitionType": 1,
          "giftSource": 1,
          "isCustom": false,
          "isHistory": false,
          "isSend": false,
          "messageDisplayStyle": 1,
          "messageType": 1,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "oldSubscribeStatus": 1,
          "packageId": "sample",
          "subMonth": 1,
          "subscribeType": 1,
          "subscribingStatus": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_SUBSCRIBE_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.envelope": {
      "dataInterface": "EnvelopeAutomationData",
      "sourceInterface": "WebcastEnvelopeMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.envelope",
        "timestamp": 0,
        "data": {
          "businessType": 1,
          "createAt": "sample",
          "diamondCount": 1,
          "display": 1,
          "envelopeId": "sample",
          "envelopeIdc": "sample",
          "followShowStatus": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "peopleCount": 1,
          "roomId": "sample",
          "sendUserAvatarUrl": "sample",
          "sendUserId": "sample",
          "sendUserName": "sample",
          "skinId": 1,
          "superFanCount": 1,
          "unpackAt": 1,
          "voteCount": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_ENVELOPE_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "tiktok.control": {
      "dataInterface": "ControlAutomationData",
      "sourceInterface": "WebcastControlMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.control",
        "timestamp": 0,
        "data": {
          "action": 1,
          "floatStyle": 1,
          "floatText": "sample",
          "isHistory": false,
          "kind": "sample",
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "perceptionAudienceText": "sample",
          "tips": "sample"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_CONTROL_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "tiktok.question": {
      "dataInterface": "QuestionAutomationData",
      "sourceInterface": "WebcastQuestionNewMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.question",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "answerFrom": 1,
          "answerStatus": 1,
          "content": "sample",
          "createFrom": 1,
          "createTime": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "questionId": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_QUESTION_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.room_pin": {
      "dataInterface": "RoomPinAutomationData",
      "sourceInterface": "WebcastRoomPinMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.room_pin",
        "timestamp": 0,
        "user": USER_SAMPLE,
        "data": {
          "action": 1,
          "displayDuration": 1,
          "ecStreamerKey": "sample",
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "pinMsgId": 1,
          "pinTime": 1,
          "pinnedMethod": "sample"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...ENVELOPE_FIELDS, ...DATA_FIELDS_ROOM_PIN_AUTOMATION_DATA, ...INTEL_FIELDS_USER]
    },
    "tiktok.room_notice": {
      "dataInterface": "RoomAutomationData",
      "sourceInterface": "WebcastRoomMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.room_notice",
        "timestamp": 0,
        "data": {
          "content": "sample",
          "iconUrl": "sample",
          "isHistory": false,
          "isWelcome": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "scene": "sample",
          "schema": "sample",
          "showDurationMs": 1,
          "signature": "sample",
          "signatureVersion": "sample",
          "source": 1,
          "subScene": "sample",
          "supportLandscape": false
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_ROOM_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "tiktok.banner": {
      "dataInterface": "BannerAutomationData",
      "sourceInterface": "WebcastInRoomBannerMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.banner",
        "timestamp": 0,
        "data": {
          "describe": "sample",
          "displayText": "sample",
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_BANNER_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "tiktok.goal_update": {
      "dataInterface": "GoalUpdateAutomationData",
      "sourceInterface": "WebcastGoalUpdateMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.goal_update",
        "timestamp": 0,
        "data": {
          "contributeCount": 1,
          "contributeScore": 1,
          "contributeSubgoal": {
            "giftDiamondCount": 1,
            "giftName": "sample",
            "id": 1,
            "idStr": "sample",
            "progress": 1,
            "recommendedHeader": "sample",
            "recommendedText": "sample",
            "subgoalType": 1,
            "target": 1
          },
          "contributorAvatarUrl": "sample",
          "contributorDisplayId": "sample",
          "contributorId": 1,
          "contributorIdStr": "sample",
          "giftRepeatCount": 1,
          "goalDescription": "sample",
          "goalExtra": "sample",
          "goalId": 1,
          "goalIdStr": "sample",
          "goalStatus": 1,
          "goalType": 1,
          "indicatorKey": "sample",
          "indicatorOp": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "pinInfo": {
            "pin": false,
            "pinEndTime": 1,
            "subGoalId": 1,
            "subGoalIdStr": "sample",
            "unpin": false
          },
          "statsTotalCoins": 1,
          "statsTotalContributor": 1,
          "subGoals": [],
          "updateSource": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_GOAL_UPDATE_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "tiktok.link_mic": {
      "dataInterface": "LinkMicAutomationData",
      "sourceInterface": "WebcastLinkMicMethod",
      "sampleEvent": {
        "id": "sample-event",
        "type": "tiktok.link_mic",
        "timestamp": 0,
        "data": {
          "anchorLinkmicId": 1,
          "anchorLinkmicIdStr": "sample",
          "answer": 1,
          "channelId": 1,
          "confluenceType": 1,
          "dimension": 1,
          "duration": 1,
          "fanTicket": 1,
          "fanTicketIconType": 1,
          "fromRoomId": 1,
          "fromUserId": 1,
          "inviteType": 1,
          "inviteUid": 1,
          "isHistory": false,
          "layout": 1,
          "linkedUsers": [],
          "linkmicLayout": 1,
          "matchType": 1,
          "messageType": 1,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "prompts": "sample",
          "replyPrompts": "sample",
          "replyType": 1,
          "rivalAnchorId": 1,
          "rivalLinkmicId": 1,
          "rivalLinkmicIdStr": "sample",
          "scene": 1,
          "secApplyUid": 1,
          "secFromUserId": "sample",
          "secInviteUid": 1,
          "secToUserId": "sample",
          "showPopup": false,
          "startTime": 1,
          "startTimeMs": 1,
          "subType": 1,
          "theme": "sample",
          "tips": "sample",
          "toUserId": 1,
          "totalLinkmicFanTicket": 1,
          "userId": 1,
          "vendor": 1,
          "win": false
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_LINK_MIC_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.chat": {
      "dataInterface": "ChatAutomationData",
      "sourceInterface": "WebcastChatMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.chat",
        "timestamp": 0,
        "data": {
          "args": "sample",
          "command": "sample",
          "comment": "Hello there",
          "emotes": [],
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "prefix": "sample"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_CHAT_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.follow": {
      "dataInterface": "SocialAutomationData",
      "sourceInterface": "WebcastSocialMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.follow",
        "timestamp": 0,
        "data": {
          "action": 1,
          "followCount": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "shareCount": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_SOCIAL_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.subscription": {
      "dataInterface": "SocialAutomationData",
      "sourceInterface": "WebcastSocialMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.subscription",
        "timestamp": 0,
        "data": {
          "action": 1,
          "followCount": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "shareCount": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_SOCIAL_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.gift": {
      "dataInterface": "GiftAutomationData",
      "sourceInterface": "WebcastGiftMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.gift",
        "timestamp": 0,
        "data": {
          "aggregation": {
            "cumulative": 1,
            "diamonds": 1,
            "increment": 1
          },
          "comboCount": 1,
          "diamondCount": 1,
          "giftIconUrl": "sample",
          "giftId": "5655",
          "giftName": "Rose",
          "groupId": "sample",
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "repeatCount": 1,
          "repeatEnd": false,
          "streakable": false
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_GIFT_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.like": {
      "dataInterface": "LikeAutomationData",
      "sourceInterface": "WebcastLikeMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.like",
        "timestamp": 0,
        "data": {
          "aggregation": {
            "global": {
              "previous": 1,
              "total": 1
            },
            "user": {
              "previous": 1,
              "total": 1
            }
          },
          "count": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "total": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_LIKE_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.share": {
      "dataInterface": "SocialAutomationData",
      "sourceInterface": "WebcastSocialMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.share",
        "timestamp": 0,
        "data": {
          "action": 1,
          "followCount": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "shareCount": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_SOCIAL_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.join": {
      "dataInterface": "MemberAutomationData",
      "sourceInterface": "WebcastMemberMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.join",
        "timestamp": 0,
        "data": {
          "action": 1,
          "isHistory": false,
          "memberCount": 1,
          "method": "WebcastSampleMessage",
          "msgId": "1"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_MEMBER_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.room_stats": {
      "dataInterface": "RoomStatsAutomationData",
      "sourceInterface": "WebcastRoomUserSeqMessage",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.room_stats",
        "timestamp": 0,
        "data": {
          "anonymous": 1,
          "isHistory": false,
          "method": "WebcastSampleMessage",
          "msgId": "1",
          "popularity": 1,
          "totalUsers": 1,
          "viewers": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_ROOM_STATS_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.connected": {
      "dataInterface": "ConnectionAutomationData",
      "sourceInterface": "ConnectionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.connected",
        "timestamp": 0,
        "data": {
          "roomId": "sample",
          "uniqueId": "sample"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_CONNECTION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "live.disconnected": {
      "dataInterface": "ConnectionAutomationData",
      "sourceInterface": "ConnectionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "live.disconnected",
        "timestamp": 0,
        "data": {
          "roomId": "sample",
          "uniqueId": "sample"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_CONNECTION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "points.awarded": {
      "dataInterface": "PointsAwardedAutomationData",
      "sourceInterface": "PointsAwardedAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "points.awarded",
        "timestamp": 0,
        "data": {
          "currencyName": "sample",
          "delta": 1,
          "level": 1,
          "reason": "sample",
          "totalPoints": 1,
          "uniqueId": "sample"
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_POINTS_AWARDED_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "plugin.emit": {
      "dataInterface": "PluginEmitAutomationData",
      "sourceInterface": "PluginEmitAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "plugin.emit",
        "timestamp": 0,
        "data": {
          "depth": 0,
          "emitType": "plugin.sample",
          "payload": {}
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_PLUGIN_EMIT_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "competition.started": {
      "dataInterface": "CompetitionAutomationData",
      "sourceInterface": "CompetitionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "competition.started",
        "timestamp": 0,
        "data": {
          "actionId": "sample",
          "actionStatus": "pending",
          "competitionId": "sample",
          "creatorId": "sample",
          "generation": 1,
          "optionId": "sample",
          "rankingId": "sample",
          "roomId": "sample",
          "selectionId": "sample",
          "selectionMode": "highest_score",
          "winnerId": "sample",
          "winnerScore": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_COMPETITION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "competition.paused": {
      "dataInterface": "CompetitionAutomationData",
      "sourceInterface": "CompetitionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "competition.paused",
        "timestamp": 0,
        "data": {
          "actionId": "sample",
          "actionStatus": "pending",
          "competitionId": "sample",
          "creatorId": "sample",
          "generation": 1,
          "optionId": "sample",
          "rankingId": "sample",
          "roomId": "sample",
          "selectionId": "sample",
          "selectionMode": "highest_score",
          "winnerId": "sample",
          "winnerScore": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_COMPETITION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "competition.resumed": {
      "dataInterface": "CompetitionAutomationData",
      "sourceInterface": "CompetitionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "competition.resumed",
        "timestamp": 0,
        "data": {
          "actionId": "sample",
          "actionStatus": "pending",
          "competitionId": "sample",
          "creatorId": "sample",
          "generation": 1,
          "optionId": "sample",
          "rankingId": "sample",
          "roomId": "sample",
          "selectionId": "sample",
          "selectionMode": "highest_score",
          "winnerId": "sample",
          "winnerScore": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_COMPETITION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "competition.cancelled": {
      "dataInterface": "CompetitionAutomationData",
      "sourceInterface": "CompetitionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "competition.cancelled",
        "timestamp": 0,
        "data": {
          "actionId": "sample",
          "actionStatus": "pending",
          "competitionId": "sample",
          "creatorId": "sample",
          "generation": 1,
          "optionId": "sample",
          "rankingId": "sample",
          "roomId": "sample",
          "selectionId": "sample",
          "selectionMode": "highest_score",
          "winnerId": "sample",
          "winnerScore": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_COMPETITION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "competition.finished": {
      "dataInterface": "CompetitionAutomationData",
      "sourceInterface": "CompetitionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "competition.finished",
        "timestamp": 0,
        "data": {
          "actionId": "sample",
          "actionStatus": "pending",
          "competitionId": "sample",
          "creatorId": "sample",
          "generation": 1,
          "optionId": "sample",
          "rankingId": "sample",
          "roomId": "sample",
          "selectionId": "sample",
          "selectionMode": "highest_score",
          "winnerId": "sample",
          "winnerScore": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_COMPETITION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "competition.winner.selected": {
      "dataInterface": "CompetitionAutomationData",
      "sourceInterface": "CompetitionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "competition.winner.selected",
        "timestamp": 0,
        "data": {
          "actionId": "sample",
          "actionStatus": "pending",
          "competitionId": "sample",
          "creatorId": "sample",
          "generation": 1,
          "optionId": "sample",
          "rankingId": "sample",
          "roomId": "sample",
          "selectionId": "sample",
          "selectionMode": "highest_score",
          "winnerId": "sample",
          "winnerScore": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_COMPETITION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "competition.action.completed": {
      "dataInterface": "CompetitionAutomationData",
      "sourceInterface": "CompetitionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "competition.action.completed",
        "timestamp": 0,
        "data": {
          "actionId": "sample",
          "actionStatus": "pending",
          "competitionId": "sample",
          "creatorId": "sample",
          "generation": 1,
          "optionId": "sample",
          "rankingId": "sample",
          "roomId": "sample",
          "selectionId": "sample",
          "selectionMode": "highest_score",
          "winnerId": "sample",
          "winnerScore": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_COMPETITION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    },
    "competition.action.failed": {
      "dataInterface": "CompetitionAutomationData",
      "sourceInterface": "CompetitionAutomationData",
      "sampleEvent": {
        "id": "sample-event",
        "type": "competition.action.failed",
        "timestamp": 0,
        "data": {
          "actionId": "sample",
          "actionStatus": "pending",
          "competitionId": "sample",
          "creatorId": "sample",
          "generation": 1,
          "optionId": "sample",
          "rankingId": "sample",
          "roomId": "sample",
          "selectionId": "sample",
          "selectionMode": "highest_score",
          "winnerId": "sample",
          "winnerScore": 1
        },
        "intel": INTEL_SAMPLE_DEFAULT
      },
      "fields": [...DATA_FIELDS_COMPETITION_AUTOMATION_DATA, ...INTEL_FIELDS_PROCESSING]
    }
  }
} as const satisfies Record<string, unknown>;
