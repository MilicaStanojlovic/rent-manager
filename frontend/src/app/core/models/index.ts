// ─── Auth ───

export interface User {
  id: string;
  email: string;
  first_name: string;
  last_name: string;
  role: 'LANDLORD' | 'TENANT' | 'SYSTEM_ADMIN';
  phone?: string;
  is_active: boolean;
  created_at: string;
}

export interface AuthResponse {
  token: string;
  user: User;
}

export interface LoginRequest {
  email: string;
  password: string;
}

export interface RegisterRequest {
  email: string;
  password: string;
  first_name: string;
  last_name: string;
  role: 'Landlord' | 'Tenant';
  phone?: string;
}

// ─── Property ───

export interface Property {
  id: string;
  landlord_id: string;
  name: string;
  address: string;
  city: string;
  property_type: string;
  size_sqm?: number;
  rooms?: number;
  description?: string;
  image_url?: string;
  is_active: boolean;
  created_at: string;
  updated_at: string;
}

export interface CreatePropertyRequest {
  name: string;
  address: string;
  city: string;
  property_type: string;
  size_sqm?: number;
  rooms?: number;
  description?: string;
  image_url?: string;
}

// ─── Contract ───

export interface Contract {
  id: string;
  property_id: string;
  landlord_id: string;
  tenant_id: string;
  start_date: string;
  end_date: string;
  monthly_rent: number;
  deposit: number;
  status: 'ACTIVE' | 'EXPIRED' | 'TERMINATED' | 'DRAFT';
  notes?: string;
  created_at: string;
  updated_at: string;
}

export interface CreateContractRequest {
  property_id: string;
  tenant_id: string;
  start_date: string;
  end_date: string;
  monthly_rent: number;
  deposit: number;
  notes?: string;
}

// ─── Obligation ───

export interface Obligation {
  id: string;
  contract_id: string;
  tenant_id: string;
  landlord_id: string;
  obligation_type: 'RENT' | 'UTILITIES' | 'OTHER';
  amount: number;
  due_date: string;
  status: 'PENDING' | 'PAID' | 'OVERDUE' | 'PARTIALLY_PAID';
  description?: string;
  created_at: string;
  updated_at: string;
}

export interface CreateObligationRequest {
  contract_id: string;
  tenant_id: string;
  obligation_type: string;
  amount: number;
  due_date: string;
  description?: string;
}

export interface ObligationSummary {
  total_obligations: number;
  total_amount: number;
  paid_amount: number;
  outstanding_amount: number;
  overdue_count: number;
}

// ─── Payment ───

export interface Payment {
  id: string;
  obligation_id: string;
  tenant_id: string;
  amount: number;
  payment_date: string;
  payment_method?: string;
  proof_url?: string;
  note?: string;
  created_at: string;
}

export interface CreatePaymentRequest {
  obligation_id: string;
  amount: number;
  payment_date: string;
  payment_method?: string;
  proof_url?: string;
  note?: string;
}

// ─── Maintenance ───

export interface MaintenanceRequest {
  id: string;
  property_id: string;
  tenant_id: string;
  landlord_id: string;
  title: string;
  description: string;
  priority: 'LOW' | 'MEDIUM' | 'HIGH' | 'URGENT';
  status: 'REPORTED' | 'IN_PROGRESS' | 'RESOLVED' | 'CLOSED';
  category?: string;
  image_url?: string;
  resolved_at?: string;
  created_at: string;
  updated_at: string;
}

export interface CreateMaintenanceRequest {
  property_id: string;
  landlord_id: string;
  title: string;
  description: string;
  priority?: string;
  category?: string;
  image_url?: string;
}

export interface StatusHistory {
  id: string;
  request_id: string;
  old_status: string;
  new_status: string;
  changed_by: string;
  note?: string;
  created_at: string;
}
