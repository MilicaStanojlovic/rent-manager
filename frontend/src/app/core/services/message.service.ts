import { Injectable } from '@angular/core';
import { HttpClient } from '@angular/common/http';

export interface Conversation {
  id: string;
  contract_id: string;
  landlord_id: string;
  tenant_id: string;
  subject?: string;
  last_message_at: string;
  created_at: string;
  last_message?: string;
  unread_count: number;
}

export interface ChatMessage {
  id: string;
  conversation_id: string;
  sender_id: string;
  content: string;
  is_read: boolean;
  created_at: string;
}

@Injectable({ providedIn: 'root' })
export class MessageService {
  constructor(private http: HttpClient) {}

  getConversations() {
    return this.http.get<Conversation[]>('/api/messages/conversations');
  }

  createConversation(data: { contract_id: string; landlord_id: string; tenant_id: string; subject?: string }) {
    return this.http.post<Conversation>('/api/messages/conversations', data);
  }

  getMessages(conversationId: string) {
    return this.http.get<ChatMessage[]>(`/api/messages/conversations/${conversationId}/messages`);
  }

  sendMessage(conversationId: string, content: string) {
    return this.http.post<ChatMessage>(`/api/messages/conversations/${conversationId}/messages`, { content });
  }

  markRead(conversationId: string) {
    return this.http.put(`/api/messages/conversations/${conversationId}/read`, {});
  }

  getUnreadCount() {
    return this.http.get<{ unread: number }>('/api/messages/unread-count');
  }
}
