// THIS FILE IS GENERATED. Run bun scripts/task.ts contracts.

import type { JsonValue } from './json-value.ts';

export type ActionStatus = "pending" | "running" | "completed" | "failed" | "uncertain";

export interface AutomationCreator {
  "roomId": string;
  "uniqueId": string;
}

export interface AutomationEvent {
  "connectionId"?: string | null;
  "creator"?: { "roomId": string; "uniqueId": string } | null;
  "data": JsonValue;
  "id": string;
  "intel"?: { "comment": { "casefolded": string | null; "composition": { "allCaps": boolean | null; "digits": number | null; "elongated": boolean | null; "emojiCount": number | null; "emojiOnly": boolean | null; "emojiRatio": number | null; "letters": number | null; "mentions": number | null; "repetitionScore": number | null; "urls": number | null } | null; "language": { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null; "nfc": string | null; "nfkc": string | null; "normalized": string | null; "obfuscation": { "confusables": boolean | null; "detected": boolean | null; "flags": JsonValue[] | null; "leetspeak": boolean | null; "mixedScripts": boolean | null; "punctuationFlood": boolean | null; "repetition": boolean | null; "score": number | null } | null; "rebus": { "candidate": string | null; "confidence": number | null; "score": number | null; "strong": boolean | null } | null; "spam": { "calibrated": boolean | null; "model": string | null; "reasons": JsonValue[] | null; "score": number | null } | null; "truncated": boolean; "tts": { "confidence": number | null; "language": string | null; "pronunciation": { "confidence": number | null; "dialect": string | null; "ipa": string | null; "language": string | null } | null; "reason": string | null; "source": string | null; "speak": boolean; "text": string } | null; "unicode": { "bidirectional": number | null; "confusables": number | null; "invisible": number | null; "mixedScripts": boolean | null; "score": number | null; "suspicious": boolean | null } | null } | null; "decisions": { "action": string | string | string | string | string; "confidence": number | null; "decider": { "id": string; "kind": string }; "evidenceRefs": string[]; "policy": { "id": string; "revision": number | null } | null; "reasons": string[]; "schemaVersion": number; "status": string | string | string | string | string; "targets": string | string | string | string[] }[]; "processing": { "status": string } | null; "providers": JsonValue; "user": { "nickname": { "language": { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null; "normalized": string | null; "tts": { "confidence": number | null; "language": string | null; "pronunciation": { "confidence": number | null; "dialect": string | null; "ipa": string | null; "language": string | null } | null; "reason": string | null; "source": string | null; "speak": boolean; "text": string } | null } | null; "uniqueId": { "composition": { "allCaps": boolean | null; "digits": number | null; "elongated": boolean | null; "emojiCount": number | null; "emojiOnly": boolean | null; "emojiRatio": number | null; "letters": number | null; "mentions": number | null; "repetitionScore": number | null; "urls": number | null } | null; "language": { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null } | null } | null } | null;
  "points"?: { "delta": number; "level": number; "total": number } | null;
  "sourceEventId"?: string | null;
  "timestamp": number;
  "type": string;
  "user"?: { "avatarUrl": string | null; "isModerator": boolean | null; "isSubscriber": boolean | null; "nickname": string; "secUid": string; "uniqueId": string; "userId": string | null } | null;
}

export interface AutomationPoints {
  "delta": number;
  "level": number;
  "total": number;
}

export interface AutomationUser {
  "avatarUrl"?: string | null;
  "isModerator"?: boolean | null;
  "isSubscriber"?: boolean | null;
  "nickname": string;
  "secUid": string;
  "uniqueId": string;
  "userId"?: string | null;
}

export interface BannerAutomationData {
  "describe": string;
  "displayText": string;
  "isHistory": boolean;
  "method": string;
  "msgId": string;
}

export interface ChatAutomationData {
  "args"?: string | null;
  "command"?: string | null;
  "comment": string;
  "emotes"?: { "emoteType": number | null; "id": string; "imageUrl": string | null; "index": number | null; "packageId": string | null; "shortcode": string | null }[];
  "isHistory": boolean;
  "method": string;
  "msgId": string;
  "prefix"?: string | null;
}

export interface ChatAutomationEmote {
  "emoteType"?: number | null;
  "id": string;
  "imageUrl"?: string | null;
  "index"?: number | null;
  "packageId"?: string | null;
  "shortcode"?: string | null;
}

export interface CompetitionAutomationData {
  "actionId"?: string | null;
  "actionStatus"?: "pending" | "running" | "completed" | "failed" | "uncertain" | null;
  "competitionId": string;
  "creatorId": string;
  "generation": number;
  "optionId"?: string | null;
  "rankingId": string;
  "roomId": string;
  "selectionId"?: string | null;
  "selectionMode"?: "highest_score" | "uniform_random" | "weighted_random" | null;
  "winnerId"?: string | null;
  "winnerScore"?: number | null;
}

export interface ConnectionAutomationData {
  "roomId": string;
  "uniqueId": string;
}

export interface ControlAutomationData {
  "action": number;
  "floatStyle": number;
  "floatText": string;
  "isHistory": boolean;
  "kind": string;
  "method": string;
  "msgId": string;
  "perceptionAudienceText": string;
  "tips": string;
}

export interface CounterTransition {
  "previous": number;
  "total": number;
}

export type DecisionAction = string | string | string | string | string;

export interface DecisionActor {
  "id": string;
  "kind": string;
}

export interface DecisionPolicyRef {
  "id": string;
  "revision"?: number | null;
}

export type DecisionStatus = string | string | string | string | string;

export type DecisionTarget = string | string | string | string;

export interface EmoteChatAutomationData {
  "emotes"?: { "emoteType": number | null; "id": string; "imageUrl": string | null; "index": number | null; "packageId": string | null; "shortcode": string | null }[];
  "isHistory": boolean;
  "method": string;
  "msgId": string;
}

export interface EnvelopeAutomationData {
  "businessType": number;
  "createAt": string;
  "diamondCount": number;
  "display": number;
  "envelopeId": string;
  "envelopeIdc": string;
  "followShowStatus": number;
  "isHistory": boolean;
  "method": string;
  "msgId": string;
  "peopleCount": number;
  "roomId": string;
  "sendUserAvatarUrl"?: string | null;
  "sendUserId": string;
  "sendUserName": string;
  "skinId": number;
  "superFanCount": number;
  "unpackAt": number;
  "voteCount": number;
}

export interface EventDecision {
  "action": string | string | string | string | string;
  "confidence"?: number | null;
  "decider": { "id": string; "kind": string };
  "evidenceRefs"?: string[];
  "policy"?: { "id": string; "revision": number | null } | null;
  "reasons"?: string[];
  "schemaVersion": number;
  "status": string | string | string | string | string;
  "targets"?: string | string | string | string[];
}

export interface EventIntel {
  "comment"?: { "casefolded": string | null; "composition": { "allCaps": boolean | null; "digits": number | null; "elongated": boolean | null; "emojiCount": number | null; "emojiOnly": boolean | null; "emojiRatio": number | null; "letters": number | null; "mentions": number | null; "repetitionScore": number | null; "urls": number | null } | null; "language": { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null; "nfc": string | null; "nfkc": string | null; "normalized": string | null; "obfuscation": { "confusables": boolean | null; "detected": boolean | null; "flags": JsonValue[] | null; "leetspeak": boolean | null; "mixedScripts": boolean | null; "punctuationFlood": boolean | null; "repetition": boolean | null; "score": number | null } | null; "rebus": { "candidate": string | null; "confidence": number | null; "score": number | null; "strong": boolean | null } | null; "spam": { "calibrated": boolean | null; "model": string | null; "reasons": JsonValue[] | null; "score": number | null } | null; "truncated": boolean; "tts": { "confidence": number | null; "language": string | null; "pronunciation": { "confidence": number | null; "dialect": string | null; "ipa": string | null; "language": string | null } | null; "reason": string | null; "source": string | null; "speak": boolean; "text": string } | null; "unicode": { "bidirectional": number | null; "confusables": number | null; "invisible": number | null; "mixedScripts": boolean | null; "score": number | null; "suspicious": boolean | null } | null } | null;
  "decisions"?: { "action": string | string | string | string | string; "confidence": number | null; "decider": { "id": string; "kind": string }; "evidenceRefs": string[]; "policy": { "id": string; "revision": number | null } | null; "reasons": string[]; "schemaVersion": number; "status": string | string | string | string | string; "targets": string | string | string | string[] }[];
  "processing"?: { "status": string } | null;
  "providers"?: JsonValue;
  "user"?: { "nickname": { "language": { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null; "normalized": string | null; "tts": { "confidence": number | null; "language": string | null; "pronunciation": { "confidence": number | null; "dialect": string | null; "ipa": string | null; "language": string | null } | null; "reason": string | null; "source": string | null; "speak": boolean; "text": string } | null } | null; "uniqueId": { "composition": { "allCaps": boolean | null; "digits": number | null; "elongated": boolean | null; "emojiCount": number | null; "emojiOnly": boolean | null; "emojiRatio": number | null; "letters": number | null; "mentions": number | null; "repetitionScore": number | null; "urls": number | null } | null; "language": { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null } | null } | null;
}

export interface GiftAggregation {
  "cumulative": number;
  "diamonds": number;
  "increment": number;
}

export interface GiftAutomationData {
  "aggregation"?: { "cumulative": number; "diamonds": number; "increment": number } | null;
  "comboCount": number;
  "diamondCount": number;
  "giftIconUrl"?: string | null;
  "giftId": string;
  "giftName": string;
  "groupId": string;
  "isHistory": boolean;
  "method": string;
  "msgId": string;
  "repeatCount": number;
  "repeatEnd": boolean;
  "streakable": boolean;
}

export interface GoalPinInfoAutomationData {
  "pin": boolean;
  "pinEndTime": number;
  "subGoalId": number;
  "subGoalIdStr": string;
  "unpin": boolean;
}

export interface GoalSubGoalAutomationData {
  "giftDiamondCount": number;
  "giftName": string;
  "id": number;
  "idStr": string;
  "progress": number;
  "recommendedHeader": string;
  "recommendedText": string;
  "subgoalType": number;
  "target": number;
}

export interface GoalUpdateAutomationData {
  "contributeCount": number;
  "contributeScore": number;
  "contributeSubgoal"?: { "giftDiamondCount": number; "giftName": string; "id": number; "idStr": string; "progress": number; "recommendedHeader": string; "recommendedText": string; "subgoalType": number; "target": number } | null;
  "contributorAvatarUrl"?: string | null;
  "contributorDisplayId": string;
  "contributorId": number;
  "contributorIdStr": string;
  "giftRepeatCount": number;
  "goalDescription": string;
  "goalExtra": string;
  "goalId": number;
  "goalIdStr": string;
  "goalStatus": number;
  "goalType": number;
  "indicatorKey": string;
  "indicatorOp": number;
  "isHistory": boolean;
  "method": string;
  "msgId": string;
  "pinInfo"?: { "pin": boolean; "pinEndTime": number; "subGoalId": number; "subGoalIdStr": string; "unpin": boolean } | null;
  "statsTotalCoins": number;
  "statsTotalContributor": number;
  "subGoals"?: { "giftDiamondCount": number; "giftName": string; "id": number; "idStr": string; "progress": number; "recommendedHeader": string; "recommendedText": string; "subgoalType": number; "target": number }[];
  "updateSource": number;
}

export interface IntelComment {
  "casefolded"?: string | null;
  "composition"?: { "allCaps": boolean | null; "digits": number | null; "elongated": boolean | null; "emojiCount": number | null; "emojiOnly": boolean | null; "emojiRatio": number | null; "letters": number | null; "mentions": number | null; "repetitionScore": number | null; "urls": number | null } | null;
  "language"?: { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null;
  "nfc"?: string | null;
  "nfkc"?: string | null;
  "normalized"?: string | null;
  "obfuscation"?: { "confusables": boolean | null; "detected": boolean | null; "flags": JsonValue[] | null; "leetspeak": boolean | null; "mixedScripts": boolean | null; "punctuationFlood": boolean | null; "repetition": boolean | null; "score": number | null } | null;
  "rebus"?: { "candidate": string | null; "confidence": number | null; "score": number | null; "strong": boolean | null } | null;
  "spam"?: { "calibrated": boolean | null; "model": string | null; "reasons": JsonValue[] | null; "score": number | null } | null;
  "truncated"?: boolean;
  "tts"?: { "confidence": number | null; "language": string | null; "pronunciation": { "confidence": number | null; "dialect": string | null; "ipa": string | null; "language": string | null } | null; "reason": string | null; "source": string | null; "speak": boolean; "text": string } | null;
  "unicode"?: { "bidirectional": number | null; "confusables": number | null; "invisible": number | null; "mixedScripts": boolean | null; "score": number | null; "suspicious": boolean | null } | null;
}

export interface IntelComposition {
  "allCaps"?: boolean | null;
  "digits"?: number | null;
  "elongated"?: boolean | null;
  "emojiCount"?: number | null;
  "emojiOnly"?: boolean | null;
  "emojiRatio"?: number | null;
  "letters"?: number | null;
  "mentions"?: number | null;
  "repetitionScore"?: number | null;
  "urls"?: number | null;
}

export interface IntelHandle {
  "composition"?: { "allCaps": boolean | null; "digits": number | null; "elongated": boolean | null; "emojiCount": number | null; "emojiOnly": boolean | null; "emojiRatio": number | null; "letters": number | null; "mentions": number | null; "repetitionScore": number | null; "urls": number | null } | null;
  "language"?: { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null;
}

export interface IntelLanguage {
  "candidates"?: JsonValue[] | null;
  "confidence": number;
  "top": string;
}

export interface IntelLanguageCandidate {
  "confidence": number;
  "language": string;
}

export interface IntelNickname {
  "language"?: { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null;
  "normalized"?: string | null;
  "tts"?: { "confidence": number | null; "language": string | null; "pronunciation": { "confidence": number | null; "dialect": string | null; "ipa": string | null; "language": string | null } | null; "reason": string | null; "source": string | null; "speak": boolean; "text": string } | null;
}

export interface IntelObfuscation {
  "confusables"?: boolean | null;
  "detected"?: boolean | null;
  "flags"?: JsonValue[] | null;
  "leetspeak"?: boolean | null;
  "mixedScripts"?: boolean | null;
  "punctuationFlood"?: boolean | null;
  "repetition"?: boolean | null;
  "score"?: number | null;
}

export interface IntelProcessing {
  "status": string;
}

export interface IntelPronunciation {
  "confidence"?: number | null;
  "dialect"?: string | null;
  "ipa"?: string | null;
  "language"?: string | null;
}

export interface IntelRebus {
  "candidate"?: string | null;
  "confidence"?: number | null;
  "score"?: number | null;
  "strong"?: boolean | null;
}

export interface IntelSpam {
  "calibrated"?: boolean | null;
  "model"?: string | null;
  "reasons"?: JsonValue[] | null;
  "score"?: number | null;
}

export interface IntelTts {
  "confidence"?: number | null;
  "language"?: string | null;
  "pronunciation"?: { "confidence": number | null; "dialect": string | null; "ipa": string | null; "language": string | null } | null;
  "reason"?: string | null;
  "source"?: string | null;
  "speak"?: boolean;
  "text": string;
}

export interface IntelUnicode {
  "bidirectional"?: number | null;
  "confusables"?: number | null;
  "invisible"?: number | null;
  "mixedScripts"?: boolean | null;
  "score"?: number | null;
  "suspicious"?: boolean | null;
}

export interface IntelUser {
  "nickname"?: { "language": { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null; "normalized": string | null; "tts": { "confidence": number | null; "language": string | null; "pronunciation": { "confidence": number | null; "dialect": string | null; "ipa": string | null; "language": string | null } | null; "reason": string | null; "source": string | null; "speak": boolean; "text": string } | null } | null;
  "uniqueId"?: { "composition": { "allCaps": boolean | null; "digits": number | null; "elongated": boolean | null; "emojiCount": number | null; "emojiOnly": boolean | null; "emojiRatio": number | null; "letters": number | null; "mentions": number | null; "repetitionScore": number | null; "urls": number | null } | null; "language": { "candidates": JsonValue[] | null; "confidence": number; "top": string } | null } | null;
}

export interface LikeAggregation {
  "global"?: { "previous": number; "total": number } | null;
  "user"?: { "previous": number; "total": number } | null;
}

export interface LikeAutomationData {
  "aggregation"?: { "global": { "previous": number; "total": number } | null; "user": { "previous": number; "total": number } | null } | null;
  "count": number;
  "isHistory": boolean;
  "method": string;
  "msgId": string;
  "total": number;
}

export interface LinkMicAutomationData {
  "anchorLinkmicId": number;
  "anchorLinkmicIdStr": string;
  "answer": number;
  "channelId": number;
  "confluenceType": number;
  "dimension": number;
  "duration": number;
  "fanTicket": number;
  "fanTicketIconType": number;
  "fromRoomId": number;
  "fromUserId": number;
  "inviteType": number;
  "inviteUid": number;
  "isHistory": boolean;
  "layout": number;
  "linkedUsers"?: { "avatarUrl": string | null; "isModerator": boolean | null; "isSubscriber": boolean | null; "nickname": string; "secUid": string; "uniqueId": string; "userId": string | null }[];
  "linkmicLayout": number;
  "matchType": number;
  "messageType": number;
  "method": string;
  "msgId": string;
  "prompts": string;
  "replyPrompts": string;
  "replyType": number;
  "rivalAnchorId": number;
  "rivalLinkmicId": number;
  "rivalLinkmicIdStr": string;
  "scene": number;
  "secApplyUid": number;
  "secFromUserId": string;
  "secInviteUid": number;
  "secToUserId": string;
  "showPopup": boolean;
  "startTime": number;
  "startTimeMs": number;
  "subType": number;
  "theme": string;
  "tips": string;
  "toUserId": number;
  "totalLinkmicFanTicket": number;
  "userId": number;
  "vendor": number;
  "win": boolean;
}

export interface MemberAutomationData {
  "action": number;
  "isHistory": boolean;
  "memberCount": number;
  "method": string;
  "msgId": string;
}

export interface PluginEmitAutomationData {
  "depth": number;
  "emitType": string;
  "payload": JsonValue;
}

export interface PointsAwardedAutomationData {
  "currencyName": string;
  "delta": number;
  "level": number;
  "reason": string;
  "totalPoints": number;
  "uniqueId": string;
}

export interface QuestionAutomationData {
  "answerFrom": number;
  "answerStatus": number;
  "content": string;
  "createFrom": number;
  "createTime": number;
  "isHistory": boolean;
  "method": string;
  "msgId": string;
  "questionId": number;
}

export interface RoomAutomationData {
  "content": string;
  "iconUrl"?: string | null;
  "isHistory": boolean;
  "isWelcome": boolean;
  "method": string;
  "msgId": string;
  "scene": string;
  "schema": string;
  "showDurationMs": number;
  "signature": string;
  "signatureVersion": string;
  "source": number;
  "subScene": string;
  "supportLandscape": boolean;
}

export interface RoomPinAutomationData {
  "action": number;
  "displayDuration": number;
  "ecStreamerKey": string;
  "isHistory": boolean;
  "method": string;
  "msgId": string;
  "pinMsgId": number;
  "pinTime": number;
  "pinnedMethod": string;
}

export interface RoomStatsAutomationData {
  "anonymous": number;
  "isHistory": boolean;
  "method": string;
  "msgId": string;
  "popularity": number;
  "totalUsers": number;
  "viewers": number;
}

export type SelectionMode = "highest_score" | "uniform_random" | "weighted_random";

export interface SocialAutomationData {
  "action": number;
  "followCount": number;
  "isHistory": boolean;
  "method": string;
  "msgId": string;
  "shareCount": number;
}

export interface SubscribeAutomationData {
  "exhibitionType": number;
  "giftSource": number;
  "isCustom": boolean;
  "isHistory": boolean;
  "isSend": boolean;
  "messageDisplayStyle": number;
  "messageType": number;
  "method": string;
  "msgId": string;
  "oldSubscribeStatus": number;
  "packageId": string;
  "subMonth": number;
  "subscribeType": number;
  "subscribingStatus": number;
}
