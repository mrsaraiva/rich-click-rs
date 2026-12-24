#include <napi.h>

#include <atomic>
#include <cstddef>
#include <cstdint>
#include <limits>
#include <memory>
#include <mutex>
#include <string>
#include <thread>
#include <unordered_set>

#include "rich_click.h"

namespace rich_click_node {

constexpr RichClickResult kAbiMismatch = 0xffff'fffeU;
constexpr std::uint64_t kRequiredFeatures =
    RICH_CLICK_FEATURE_OWNED_BUFFERS | RICH_CLICK_FEATURE_CONFIG_BUILDER |
    RICH_CLICK_FEATURE_RENDER_HELP | RICH_CLICK_FEATURE_RENDER_ERROR |
    RICH_CLICK_FEATURE_PLAIN_OUTPUT | RICH_CLICK_FEATURE_ANSI_OUTPUT |
    RICH_CLICK_FEATURE_STRUCTURED_FAILURES | RICH_CLICK_FEATURE_CONCURRENT_CONFIG |
    RICH_CLICK_FEATURE_SEMANTIC_PARAMETER_TABLES;

enum class OwnerKind { Builder, Config, Closed };
struct Owner {
  OwnerKind kind;
  void *pointer;
  std::uint32_t output_mode;
};
struct AddonData {
  explicit AddonData(napi_env value) : env(value), thread(std::this_thread::get_id()) {}
  napi_env env;
  std::thread::id thread;
  bool abi_checked{false};
  Napi::FunctionReference error_class;
};
std::atomic<std::uint64_t> g_owners_created{0};
std::atomic<std::uint64_t> g_owners_destroyed{0};
std::mutex g_render_mutex;
std::mutex g_owner_registry_mutex;
std::unordered_set<Owner *> g_owner_registry;

AddonData *Data(Napi::Env env) {
  auto *data = env.GetInstanceData<AddonData>();
  if (data == nullptr || data->env != static_cast<napi_env>(env) ||
      data->thread != std::this_thread::get_id()) {
    throw Napi::Error::New(env, "rich-click-rs operation used from the wrong Node environment thread");
  }
  return data;
}

bool KnownResult(RichClickResult result) {
  return result <= RICH_CLICK_ERROR_INVALID_STATE;
}

Napi::Object FailureDetails(Napi::Env env, RichClickResult code,
                            const RichClickFailure *failure) {
  Napi::Object details = Napi::Object::New(env);
  details.Set("code", Napi::Number::New(env, code));
  if (failure == nullptr)
    return details;
  details.Set("domain", Napi::Number::New(env, failure->domain));
  details.Set("detailCode", Napi::Number::New(env, failure->detail_code));
  if (failure->has_snapshot_offset != 0)
    details.Set("snapshotOffset", Napi::BigInt::New(env, failure->snapshot_offset));
  auto copy_text = [&](const char *name, const RichClickBuffer &buffer) {
    if (buffer.data != nullptr && buffer.len != 0 &&
        buffer.len <= static_cast<std::uint64_t>(std::numeric_limits<std::size_t>::max())) {
      details.Set(name, Napi::String::New(env, reinterpret_cast<const char *>(buffer.data),
                                          static_cast<std::size_t>(buffer.len)));
    }
  };
  copy_text("fieldPath", failure->field_path);
  copy_text("diagnostic", failure->diagnostic);
  return details;
}

[[noreturn]] void ThrowRich(Napi::Env env, RichClickResult code, const char *operation,
                            const RichClickFailure *failure = nullptr) {
  AddonData *data = Data(env);
  if (!KnownResult(code))
    code = kAbiMismatch;
  const std::string message = std::string(operation) + " failed (rich-click result " +
                              std::to_string(code) + ")";
  Napi::Object details = FailureDetails(env, code, failure);
  if (!data->error_class.IsEmpty()) {
    Napi::Object error = data->error_class.New({Napi::String::New(env, message), details});
    throw Napi::Error(env, error);
  }
  Napi::Error error = Napi::Error::New(env, message);
  error.Value().Set("code", Napi::Number::New(env, code));
  throw error;
}

void Check(Napi::Env env, RichClickResult result, const char *operation) {
  if (result != RICH_CLICK_OK)
    ThrowRich(env, result, operation);
}

void EnsureAbi(Napi::Env env) {
  AddonData *data = Data(env);
  if (data->abi_checked)
    return;
  RichClickAbiVersion version{};
  RichClickAbiLayout layout{};
  Check(env, rich_click_abi_version(&version), "rich_click_abi_version");
  Check(env, rich_click_abi_layout(&layout), "rich_click_abi_layout");
  const bool version_ok =
      version.abi_major == RICH_CLICK_ABI_MAJOR && version.abi_minor == RICH_CLICK_ABI_MINOR &&
      version.snapshot_major == RICH_CLICK_SNAPSHOT_MAJOR &&
      version.snapshot_minor == RICH_CLICK_SNAPSHOT_MINOR &&
      (version.feature_flags & kRequiredFeatures) == kRequiredFeatures;
  const bool layout_ok =
      layout.struct_size == sizeof(RichClickAbiLayout) &&
      layout.struct_align == alignof(RichClickAbiLayout) &&
      layout.result_size == sizeof(RichClickResult) &&
      layout.result_align == alignof(RichClickResult) &&
      layout.abi_version_size == sizeof(RichClickAbiVersion) &&
      layout.abi_version_align == alignof(RichClickAbiVersion) &&
      layout.bytes_size == sizeof(RichClickBytes) && layout.bytes_align == alignof(RichClickBytes) &&
      layout.buffer_size == sizeof(RichClickBuffer) &&
      layout.buffer_align == alignof(RichClickBuffer) &&
      layout.failure_size == sizeof(RichClickFailure) &&
      layout.failure_align == alignof(RichClickFailure) &&
      layout.receipt_size == sizeof(RichClickRenderReceipt) &&
      layout.receipt_align == alignof(RichClickRenderReceipt) &&
      layout.config_input_size == sizeof(RichClickConfigInput) &&
      layout.config_input_align == alignof(RichClickConfigInput) &&
      layout.bytes_data_offset == offsetof(RichClickBytes, data) &&
      layout.bytes_len_offset == offsetof(RichClickBytes, len) &&
      layout.buffer_data_offset == offsetof(RichClickBuffer, data) &&
      layout.buffer_len_offset == offsetof(RichClickBuffer, len) &&
      layout.buffer_receipt_offset == offsetof(RichClickBuffer, receipt) &&
      layout.failure_domain_offset == offsetof(RichClickFailure, domain) &&
      layout.failure_detail_code_offset == offsetof(RichClickFailure, detail_code) &&
      layout.failure_snapshot_offset_offset == offsetof(RichClickFailure, snapshot_offset) &&
      layout.failure_field_path_offset == offsetof(RichClickFailure, field_path) &&
      layout.failure_diagnostic_offset == offsetof(RichClickFailure, diagnostic) &&
      layout.receipt_input_sha256_offset == offsetof(RichClickRenderReceipt, input_sha256) &&
      layout.receipt_output_len_offset == offsetof(RichClickRenderReceipt, output_len) &&
      layout.config_input_max_output_bytes_offset ==
          offsetof(RichClickConfigInput, max_output_bytes) &&
      layout.reserved[0] == 0 && layout.reserved[1] == 0 && layout.reserved[2] == 0 &&
      layout.reserved[3] == 0;
  if (!version_ok || !layout_ok)
    ThrowRich(env, kAbiMismatch, "Rich Click ABI validation");
  data->abi_checked = true;
}

void DestroyOwner(Owner *owner, bool count = true) noexcept {
  if (owner == nullptr || owner->kind == OwnerKind::Closed)
    return;
  RichClickResult result = RICH_CLICK_OK;
  if (owner->kind == OwnerKind::Builder) {
    auto *pointer = static_cast<RichClickConfigBuilder *>(owner->pointer);
    result = rich_click_config_builder_destroy(&pointer);
  } else {
    auto *pointer = static_cast<RichClickConfig *>(owner->pointer);
    result = rich_click_config_destroy(&pointer);
  }
  if (result != RICH_CLICK_OK)
    std::terminate();
  owner->kind = OwnerKind::Closed;
  owner->pointer = nullptr;
  if (count)
    g_owners_destroyed.fetch_add(1, std::memory_order_relaxed);
}

Napi::External<Owner> WrapOwner(Napi::Env env, OwnerKind kind, void *pointer,
                                std::uint32_t output_mode = RICH_CLICK_OUTPUT_PLAIN) {
  std::unique_ptr<Owner> owner;
  try {
    owner = std::make_unique<Owner>(Owner{kind, pointer, output_mode});
  } catch (...) {
    Owner temporary{kind, pointer, output_mode};
    DestroyOwner(&temporary, false);
    throw;
  }
  bool registered = false;
  try {
    {
      std::lock_guard<std::mutex> lock(g_owner_registry_mutex);
      g_owner_registry.insert(owner.get());
      registered = true;
    }
    auto external = Napi::External<Owner>::New(env, owner.get(), [](Napi::Env, Owner *value) {
      {
        std::lock_guard<std::mutex> lock(g_owner_registry_mutex);
        if (g_owner_registry.erase(value) != 1)
          std::terminate();
      }
      DestroyOwner(value);
      delete value;
    });
    g_owners_created.fetch_add(1, std::memory_order_relaxed);
    (void)owner.release();
    return external;
  } catch (...) {
    if (registered) {
      std::lock_guard<std::mutex> lock(g_owner_registry_mutex);
      g_owner_registry.erase(owner.get());
    }
    DestroyOwner(owner.get(), false);
    throw;
  }
}

Owner *GetOwner(Napi::Env env, const Napi::Value &value, OwnerKind kind) {
  if (!value.IsExternal())
    throw Napi::TypeError::New(env, "invalid native owner");
  Owner *owner = value.As<Napi::External<Owner>>().Data();
  bool registered = false;
  bool live_kind = false;
  {
    std::lock_guard<std::mutex> lock(g_owner_registry_mutex);
    registered = g_owner_registry.find(owner) != g_owner_registry.end();
    if (registered)
      live_kind = owner->kind == kind && owner->pointer != nullptr;
  }
  if (!registered)
    throw Napi::TypeError::New(env, "foreign native owner");
  if (!live_kind)
    ThrowRich(env, RICH_CLICK_ERROR_INVALID_STATE, "native owner access");
  return owner;
}

Owner *GetAnyOwner(Napi::Env env, const Napi::Value &value) {
  if (!value.IsExternal())
    throw Napi::TypeError::New(env, "invalid native owner");
  Owner *owner = value.As<Napi::External<Owner>>().Data();
  bool registered = false;
  {
    std::lock_guard<std::mutex> lock(g_owner_registry_mutex);
    registered = g_owner_registry.find(owner) != g_owner_registry.end();
  }
  if (!registered)
    throw Napi::TypeError::New(env, "foreign native owner");
  return owner;
}

std::uint64_t U64(Napi::Env env, Napi::Object input, const char *name,
                  std::uint64_t fallback) {
  Napi::Value value = input.Get(name);
  if (value.IsUndefined())
    return fallback;
  bool lossless = false;
  std::uint64_t result = value.As<Napi::BigInt>().Uint64Value(&lossless);
  if (!lossless)
    throw Napi::RangeError::New(env, std::string(name) + " exceeds unsigned 64-bit range");
  return result;
}

std::uint32_t U32(Napi::Object input, const char *name, std::uint32_t fallback) {
  Napi::Value value = input.Get(name);
  return value.IsUndefined() ? fallback : value.As<Napi::Number>().Uint32Value();
}

Napi::Value Configure(const Napi::CallbackInfo &info) {
  Napi::Env env = info.Env();
  if (info.Length() != 1 || !info[0].IsFunction())
    throw Napi::TypeError::New(env, "_configure requires the RichClickError constructor");
  Data(env)->error_class = Napi::Persistent(info[0].As<Napi::Function>());
  return env.Undefined();
}

Napi::Value EnsureAbiJs(const Napi::CallbackInfo &info) {
  EnsureAbi(info.Env());
  return info.Env().Undefined();
}

Napi::Value BuilderNew(const Napi::CallbackInfo &info) {
  Napi::Env env = info.Env();
  EnsureAbi(env);
  RichClickConfigBuilder *builder = nullptr;
  Check(env, rich_click_config_builder_new(&builder), "rich_click_config_builder_new");
  return WrapOwner(env, OwnerKind::Builder, builder);
}

Napi::Value BuilderApply(const Napi::CallbackInfo &info) {
  Napi::Env env = info.Env();
  if (info.Length() != 2 || !info[1].IsObject())
    throw Napi::TypeError::New(env, "configBuilderApply requires owner and object");
  Owner *owner = GetOwner(env, info[0], OwnerKind::Builder);
  RichClickConfigInput input{};
  Check(env, rich_click_config_input_default(&input), "rich_click_config_input_default");
  Napi::Object source = info[1].As<Napi::Object>();
  input.width = U32(source, "width", input.width);
  input.height = U32(source, "height", input.height);
  input.output_mode = U32(source, "outputMode", input.output_mode);
  input.ansi_color = U32(source, "ansiColor", input.ansi_color);
  input.max_output_bytes = U64(env, source, "maxOutputBytes", input.max_output_bytes);
  input.max_total_bytes = U64(env, source, "maxTotalBytes", input.max_total_bytes);
  input.max_records = U64(env, source, "maxRecords", input.max_records);
  input.max_fields_per_record =
      U64(env, source, "maxFieldsPerRecord", input.max_fields_per_record);
  input.max_vector_elements =
      U64(env, source, "maxVectorElements", input.max_vector_elements);
  input.max_string_bytes = U64(env, source, "maxStringBytes", input.max_string_bytes);
  input.max_record_depth = U64(env, source, "maxRecordDepth", input.max_record_depth);
  Check(env, rich_click_config_builder_apply(
                 static_cast<RichClickConfigBuilder *>(owner->pointer), &input),
        "rich_click_config_builder_apply");
  owner->output_mode = input.output_mode;
  return env.Undefined();
}

Napi::Value BuilderFinish(const Napi::CallbackInfo &info) {
  Napi::Env env = info.Env();
  Owner *owner = GetOwner(env, info[0], OwnerKind::Builder);
  auto *builder = static_cast<RichClickConfigBuilder *>(owner->pointer);
  const std::uint32_t output_mode = owner->output_mode;
  RichClickConfig *config = nullptr;
  Check(env, rich_click_config_builder_finish(&builder, &config),
        "rich_click_config_builder_finish");
  owner->kind = OwnerKind::Closed;
  owner->pointer = nullptr;
  g_owners_destroyed.fetch_add(1, std::memory_order_relaxed);
  return WrapOwner(env, OwnerKind::Config, config, output_mode);
}

Napi::Value Close(const Napi::CallbackInfo &info) {
  Napi::Env env = info.Env();
  if (info.Length() != 1)
    throw Napi::TypeError::New(env, "close requires a native owner");
  DestroyOwner(GetAnyOwner(env, info[0]));
  return env.Undefined();
}

bool BufferShapeValid(const RichClickBuffer &buffer) {
  const bool neutral = buffer.data == nullptr && buffer.len == 0 && buffer.receipt == 0;
  const bool owned = buffer.data != nullptr && buffer.len != 0 && buffer.receipt != 0;
  return neutral || owned;
}

bool FailureShapeValid(const RichClickFailure &failure) {
  if (failure.struct_size != sizeof(RichClickFailure) || failure.domain > RICH_CLICK_FAILURE_PANIC ||
      failure.reserved_u32 != 0 || failure.has_snapshot_offset > 1)
    return false;
  for (std::uint8_t value : failure.reserved_u8)
    if (value != 0)
      return false;
  if (!BufferShapeValid(failure.field_path) || !BufferShapeValid(failure.diagnostic) ||
      failure.field_path.len > RICH_CLICK_MAX_FAILURE_TEXT_BYTES ||
      failure.diagnostic.len > RICH_CLICK_MAX_FAILURE_TEXT_BYTES)
    return false;
  const bool offset_absent = failure.has_snapshot_offset == 0 && failure.snapshot_offset == 0;
  switch (failure.domain) {
  case RICH_CLICK_FAILURE_NONE:
    return failure.detail_code == 0 && offset_absent && failure.field_path.receipt == 0 &&
           failure.diagnostic.receipt == 0;
  case RICH_CLICK_FAILURE_SNAPSHOT:
    return failure.detail_code != 0 &&
           (failure.has_snapshot_offset == 1 || failure.snapshot_offset == 0);
  case RICH_CLICK_FAILURE_PANIC:
    return failure.detail_code == 0 && offset_absent;
  case RICH_CLICK_FAILURE_ARGUMENT:
  case RICH_CLICK_FAILURE_CONFIG:
  case RICH_CLICK_FAILURE_RENDER:
    return failure.detail_code != 0 && offset_absent;
  default:
    return false;
  }
}

bool ResultDomainValid(RichClickResult result, const RichClickFailure &failure) {
  switch (result) {
  case RICH_CLICK_OK:
    return failure.domain == RICH_CLICK_FAILURE_NONE;
  case RICH_CLICK_ERROR_NULL_ARGUMENT:
  case RICH_CLICK_ERROR_INVALID_ARGUMENT:
    return failure.domain == RICH_CLICK_FAILURE_ARGUMENT;
  case RICH_CLICK_ERROR_INVALID_CONFIG:
    return failure.domain == RICH_CLICK_FAILURE_CONFIG;
  case RICH_CLICK_ERROR_SNAPSHOT:
  case RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_VERSION:
  case RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_FEATURE:
    return failure.domain == RICH_CLICK_FAILURE_SNAPSHOT;
  case RICH_CLICK_ERROR_RENDER:
  case RICH_CLICK_ERROR_UNSUPPORTED:
    return failure.domain == RICH_CLICK_FAILURE_RENDER;
  case RICH_CLICK_ERROR_PANIC:
    return failure.domain == RICH_CLICK_FAILURE_PANIC;
  case RICH_CLICK_ERROR_LIMIT_EXCEEDED:
    return failure.domain != RICH_CLICK_FAILURE_NONE && failure.domain != RICH_CLICK_FAILURE_PANIC;
  case RICH_CLICK_ERROR_INVALID_STATE:
    return failure.domain == RICH_CLICK_FAILURE_ARGUMENT;
  default:
    return false;
  }
}

bool ReceiptShapeValid(const RichClickRenderReceipt &receipt, std::uint32_t operation,
                       std::uint32_t output_mode, std::uint64_t output_len) {
  if (receipt.operation != operation || receipt.output_mode != output_mode ||
      receipt.output_len != output_len)
    return false;
  for (std::uint64_t value : receipt.reserved)
    if (value != 0)
      return false;
  return true;
}

bool ErrorTransactionNeutral(const RichClickBuffer &output,
                             const RichClickRenderReceipt &receipt) {
  if (output.data != nullptr || output.len != 0 || output.receipt != 0 || receipt.operation != 0 ||
      receipt.output_mode != 0 || receipt.output_len != 0 || receipt.config_fingerprint != 0)
    return false;
  for (std::uint8_t value : receipt.input_sha256)
    if (value != 0)
      return false;
  for (std::uint64_t value : receipt.reserved)
    if (value != 0)
      return false;
  return true;
}

class BufferOwner {
public:
  explicit BufferOwner(RichClickBuffer *value) : value_(value) {}
  ~BufferOwner() {
    if (active_ && BufferShapeValid(*value_))
      (void)rich_click_buffer_destroy(value_);
  }
  RichClickResult Destroy() {
    active_ = false;
    return rich_click_buffer_destroy(value_);
  }

private:
  RichClickBuffer *value_;
  bool active_{true};
};

class FailureOwner {
public:
  explicit FailureOwner(RichClickFailure *value) : value_(value) {}
  ~FailureOwner() {
    if (active_ && FailureShapeValid(*value_))
      (void)rich_click_failure_destroy(value_);
  }
  RichClickResult Destroy() {
    active_ = false;
    return rich_click_failure_destroy(value_);
  }

private:
  RichClickFailure *value_;
  bool active_{true};
};

Napi::Value Render(const Napi::CallbackInfo &info) {
  Napi::Env env = info.Env();
  EnsureAbi(env);
  if (info.Length() != 3 || !info[0].IsNumber() || !info[1].IsBuffer())
    throw Napi::TypeError::New(env, "render requires operation, private Buffer, and config");
  const std::uint32_t operation = info[0].As<Napi::Number>().Uint32Value();
  if (operation != RICH_CLICK_OPERATION_HELP && operation != RICH_CLICK_OPERATION_ERROR)
    throw Napi::RangeError::New(env, "unsupported render operation");
  Napi::Buffer<std::uint8_t> bytes = info[1].As<Napi::Buffer<std::uint8_t>>();
  Owner *owner = GetOwner(env, info[2], OwnerKind::Config);
  RichClickBytes snapshot{bytes.Data(), bytes.Length()};
  RichClickBuffer output{};
  RichClickRenderReceipt receipt{};
  RichClickFailure failure{};
  std::lock_guard<std::mutex> render_lock(g_render_mutex);
  RichClickResult result = operation == RICH_CLICK_OPERATION_HELP
                               ? rich_click_render_help(snapshot,
                                     static_cast<const RichClickConfig *>(owner->pointer),
                                     &output, &receipt, &failure)
                               : rich_click_render_error(snapshot,
                                     static_cast<const RichClickConfig *>(owner->pointer),
                                     &output, &receipt, &failure);
  BufferOwner output_owner(&output);
  FailureOwner failure_owner(&failure);
  if (!FailureShapeValid(failure))
    ThrowRich(env, kAbiMismatch, "native failure ownership receipt");
  const RichClickResult code = KnownResult(result) ? result : kAbiMismatch;
  if (!ResultDomainValid(code, failure))
    ThrowRich(env, kAbiMismatch, "native result/failure mapping");
  if (result != RICH_CLICK_OK) {
    if (!ErrorTransactionNeutral(output, receipt))
      ThrowRich(env, kAbiMismatch, "native error transaction");
    Napi::Object details = FailureDetails(env, code, &failure);
    RichClickResult destroy = failure_owner.Destroy();
    if (destroy != RICH_CLICK_OK)
      ThrowRich(env, kAbiMismatch, "rich_click_failure_destroy");
    AddonData *data = Data(env);
    const std::string message = "render failed (rich-click result " + std::to_string(code) + ")";
    if (!data->error_class.IsEmpty()) {
      Napi::Object error = data->error_class.New({Napi::String::New(env, message), details});
      throw Napi::Error(env, error);
    }
    throw Napi::Error::New(env, message);
  }
  if (!BufferShapeValid(output) ||
      (receipt.output_mode != RICH_CLICK_OUTPUT_PLAIN &&
       receipt.output_mode != RICH_CLICK_OUTPUT_ANSI) ||
      !ReceiptShapeValid(receipt, operation, owner->output_mode, output.len)) {
    ThrowRich(env, kAbiMismatch, "native render receipt");
  }
  if (output.len > static_cast<std::uint64_t>(std::numeric_limits<std::size_t>::max())) {
    throw Napi::RangeError::New(env, "rendered output exceeds Node address space");
  }
  Napi::Object rendered = Napi::Object::New(env);
  rendered.Set("bytes", Napi::Buffer<std::uint8_t>::Copy(
                            env, output.data, static_cast<std::size_t>(output.len)));
  Napi::Object receipt_value = Napi::Object::New(env);
  receipt_value.Set("operation", Napi::Number::New(env, receipt.operation));
  receipt_value.Set("outputMode", Napi::Number::New(env, receipt.output_mode));
  receipt_value.Set("inputSha256", Napi::Buffer<std::uint8_t>::Copy(env, receipt.input_sha256, 32));
  receipt_value.Set("outputLength", Napi::BigInt::New(env, receipt.output_len));
  receipt_value.Set("configFingerprint", Napi::BigInt::New(env, receipt.config_fingerprint));
  rendered.Set("receipt", receipt_value);
  Check(env, output_owner.Destroy(), "rich_click_buffer_destroy");
  Check(env, failure_owner.Destroy(), "rich_click_failure_destroy");
  return rendered;
}

Napi::Value TestStats(const Napi::CallbackInfo &info) {
  Napi::Object result = Napi::Object::New(info.Env());
  result.Set("ownersCreated", Napi::BigInt::New(
                                  info.Env(), g_owners_created.load(std::memory_order_relaxed)));
  result.Set("ownersDestroyed", Napi::BigInt::New(
                                    info.Env(), g_owners_destroyed.load(std::memory_order_relaxed)));
  return result;
}

Napi::Value MalformedBuffer(const Napi::CallbackInfo &info) {
  RichClickBuffer malformed{nullptr, 1, 7};
  if (BufferShapeValid(malformed))
    throw Napi::Error::New(info.Env(), "malformed buffer was accepted");
  ThrowRich(info.Env(), kAbiMismatch, "native buffer ownership receipt");
}

Napi::Value MalformedFailure(const Napi::CallbackInfo &info) {
  RichClickFailure malformed{};
  malformed.struct_size = sizeof(RichClickFailure);
  malformed.domain = RICH_CLICK_FAILURE_NONE;
  malformed.reserved_u8[2] = 1;
  if (FailureShapeValid(malformed))
    throw Napi::Error::New(info.Env(), "malformed failure was accepted");
  ThrowRich(info.Env(), kAbiMismatch, "native failure ownership receipt");
}

Napi::Value MalformedReceipt(const Napi::CallbackInfo &info) {
  if (info.Length() != 1 || !info[0].IsNumber())
    throw Napi::TypeError::New(info.Env(), "malformed receipt probe requires a case number");
  RichClickRenderReceipt malformed{};
  malformed.operation = RICH_CLICK_OPERATION_HELP;
  malformed.output_mode = RICH_CLICK_OUTPUT_PLAIN;
  malformed.output_len = 4;
  switch (info[0].As<Napi::Number>().Uint32Value()) {
  case 0:
    malformed.operation = 99;
    break;
  case 1:
    malformed.output_mode = 99;
    break;
  case 2:
    malformed.output_len = 5;
    break;
  case 3:
    malformed.reserved[1] = 1;
    break;
  default:
    throw Napi::RangeError::New(info.Env(), "unknown malformed receipt probe");
  }
  if (ReceiptShapeValid(malformed, RICH_CLICK_OPERATION_HELP, RICH_CLICK_OUTPUT_PLAIN, 4))
    throw Napi::Error::New(info.Env(), "malformed receipt was accepted");
  ThrowRich(info.Env(), kAbiMismatch, "native render receipt");
}

Napi::Value MalformedErrorTransaction(const Napi::CallbackInfo &info) {
  if (info.Length() != 1 || !info[0].IsNumber())
    throw Napi::TypeError::New(info.Env(), "malformed transaction probe requires a case number");
  RichClickBuffer output{};
  RichClickRenderReceipt receipt{};
  switch (info[0].As<Napi::Number>().Uint32Value()) {
  case 0:
    output.len = 1;
    break;
  case 1:
    receipt.output_len = 1;
    break;
  case 2:
    receipt.input_sha256[7] = 1;
    break;
  case 3:
    receipt.reserved[0] = 1;
    break;
  default:
    throw Napi::RangeError::New(info.Env(), "unknown malformed transaction probe");
  }
  if (ErrorTransactionNeutral(output, receipt))
    throw Napi::Error::New(info.Env(), "malformed error transaction was accepted");
  ThrowRich(info.Env(), kAbiMismatch, "native error transaction");
}

Napi::Object Init(Napi::Env env, Napi::Object exports) {
  auto *data = new AddonData(env);
  env.SetInstanceData(data);
  exports.Set("_configure", Napi::Function::New(env, Configure));
  exports.Set("ensureAbi", Napi::Function::New(env, EnsureAbiJs));
  exports.Set("configBuilderNew", Napi::Function::New(env, BuilderNew));
  exports.Set("configBuilderApply", Napi::Function::New(env, BuilderApply));
  exports.Set("configBuilderFinish", Napi::Function::New(env, BuilderFinish));
  exports.Set("close", Napi::Function::New(env, Close));
  exports.Set("render", Napi::Function::New(env, Render));
  exports.Set("_testStats", Napi::Function::New(env, TestStats));
  exports.Set("_testMalformedBuffer", Napi::Function::New(env, MalformedBuffer));
  exports.Set("_testMalformedFailure", Napi::Function::New(env, MalformedFailure));
  exports.Set("_testMalformedReceipt", Napi::Function::New(env, MalformedReceipt));
  exports.Set("_testMalformedErrorTransaction",
              Napi::Function::New(env, MalformedErrorTransaction));
  return exports;
}

} // namespace rich_click_node

Napi::Object Initialize(Napi::Env env, Napi::Object exports) {
  return rich_click_node::Init(env, exports);
}

NODE_API_MODULE(rich_click_native, Initialize)
