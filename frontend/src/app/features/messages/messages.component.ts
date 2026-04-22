import { Component, ElementRef, OnDestroy, OnInit, signal, ViewChild } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { AuthService } from '../../core/services/auth.service';
import { MessageService, Conversation, ChatMessage } from '../../core/services/message.service';
import { User } from '../../core/models';

@Component({
  selector: 'app-messages',
  standalone: true,
  imports: [CommonModule, FormsModule],
  templateUrl: './messages.component.html',
  styleUrl: './messages.component.css',
})
export class MessagesComponent implements OnInit, OnDestroy {
  @ViewChild('messageList') messageList!: ElementRef;

  conversations = signal<Conversation[]>([]);
  activeConv = signal<Conversation | null>(null);
  messages = signal<ChatMessage[]>([]);
  newMessage = '';
  sending = signal(false);

  private userMap = new Map<string, User>();
  private pollInterval: any;

  constructor(public auth: AuthService, private messageService: MessageService) {}

  currentUserId(): string { return this.auth.user()?.id || ''; }

  ngOnInit() {
    this.loadConversations();
    this.auth.getUsers().subscribe({ next: (users) => users.forEach(u => this.userMap.set(u.id, u)) });

    this.pollInterval = setInterval(() => {
      this.loadConversations();
      if (this.activeConv()) this.loadMessages(this.activeConv()!.id, false);
    }, 5000);
  }

  ngOnDestroy() { if (this.pollInterval) clearInterval(this.pollInterval); }

  loadConversations() {
    this.messageService.getConversations().subscribe({ next: (d) => this.conversations.set(d), error: () => {} });
  }

  selectConversation(conv: Conversation) {
    this.activeConv.set(conv);
    this.loadMessages(conv.id, true);
    this.messageService.markRead(conv.id).subscribe();
  }

  loadMessages(convId: string, scroll: boolean) {
    this.messageService.getMessages(convId).subscribe({
      next: (d) => { this.messages.set(d); if (scroll) setTimeout(() => this.scrollToBottom(), 100); },
    });
  }

  send() {
    const conv = this.activeConv();
    if (!conv || !this.newMessage.trim()) return;
    this.sending.set(true);
    const content = this.newMessage.trim();
    this.newMessage = '';

    this.messageService.sendMessage(conv.id, content).subscribe({
      next: (msg) => {
        this.messages.update(list => [...list, msg]);
        this.sending.set(false);
        this.scrollToBottom();
        this.loadConversations();
      },
      error: () => { this.sending.set(false); this.newMessage = content; },
    });
  }

  getOtherName(conv: Conversation): string {
    const otherId = conv.landlord_id === this.currentUserId() ? conv.tenant_id : conv.landlord_id;
    const user = this.userMap.get(otherId);
    return user ? `${user.first_name} ${user.last_name}` : 'Korisnik';
  }

  getOtherInitials(conv: Conversation): string {
    const otherId = conv.landlord_id === this.currentUserId() ? conv.tenant_id : conv.landlord_id;
    const user = this.userMap.get(otherId);
    return user ? `${user.first_name[0]}${user.last_name[0]}` : '?';
  }

  formatTime(dateStr: string): string {
    const date = new Date(dateStr);
    const now = new Date();
    if (date.toDateString() === now.toDateString()) {
      return date.toLocaleTimeString('sr-RS', { hour: '2-digit', minute: '2-digit' });
    }
    return date.toLocaleDateString('sr-RS', { day: '2-digit', month: '2-digit' }) + ' ' +
      date.toLocaleTimeString('sr-RS', { hour: '2-digit', minute: '2-digit' });
  }

  private scrollToBottom() {
    if (this.messageList?.nativeElement) {
      this.messageList.nativeElement.scrollTop = this.messageList.nativeElement.scrollHeight;
    }
  }
}
