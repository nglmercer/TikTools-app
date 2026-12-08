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
