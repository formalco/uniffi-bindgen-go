/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

use std::borrow::Borrow;

use askama::Template;
use uniffi_bindgen::interface::*;

use super::{filters, oracle, Config, TypeRenderer};

struct TypeNames {
    type_name: String,
    ffi_converter_name: String,
    ffi_converter_instance: String,
    ffi_destroyer_name: String,
    canonical_type_name: String,
}

impl TypeNames {
    fn for_type(type_: &Type, ci: &ComponentInterface) -> Self {
        Self {
            type_name: filters::type_name(type_, ci).expect("type_name"),
            ffi_converter_name: filters::ffi_converter_name(type_, ci).expect("ffi_converter_name"),
            ffi_converter_instance: filters::ffi_converter_instance(type_, ci)
                .expect("ffi_converter_instance"),
            ffi_destroyer_name: filters::ffi_destroyer_name(type_, ci).expect("ffi_destroyer_name"),
            canonical_type_name: filters::canonical_name(type_, ci).expect("canonical_name"),
        }
    }
}

macro_rules! impl_type_template_helpers {
    ($struct_name:ident) => {
        #[allow(dead_code)]
        impl<'r, 'a> $struct_name<'r, 'a> {
            fn include_once_check(&self, name: &str) -> bool {
                self.ctx.include_once_check(name)
            }

            fn add_import(&self, name: &str) -> &str {
                self.ctx.add_import(name)
            }

            fn add_local_import(&self, mod_name: &str) -> &str {
                self.ctx.add_local_import(mod_name)
            }

            fn field_type_name(&self, field: &Field, ci: &ComponentInterface) -> String {
                self.ctx.field_type_name(field, ci)
            }
        }
    };
}

macro_rules! simple_type_template {
    ($struct_name:ident, $path:literal) => {
        #[derive(Template)]
        #[template(syntax = "go", escape = "none", path = $path)]
        struct $struct_name<'r, 'a> {
            ctx: &'r TypeRenderer<'a>,
            #[allow(dead_code)]
            type_name: &'r str,
            #[allow(dead_code)]
            ffi_converter_name: &'r str,
            #[allow(dead_code)]
            ffi_converter_instance: &'r str,
            #[allow(dead_code)]
            ffi_destroyer_name: &'r str,
            #[allow(dead_code)]
            canonical_type_name: &'r str,
        }

        impl_type_template_helpers!($struct_name);
    };
}

simple_type_template!(BooleanHelperTemplate, "BooleanHelper.go");
simple_type_template!(Int8HelperTemplate, "Int8Helper.go");
simple_type_template!(Int16HelperTemplate, "Int16Helper.go");
simple_type_template!(Int32HelperTemplate, "Int32Helper.go");
simple_type_template!(Int64HelperTemplate, "Int64Helper.go");
simple_type_template!(UInt8HelperTemplate, "UInt8Helper.go");
simple_type_template!(UInt16HelperTemplate, "UInt16Helper.go");
simple_type_template!(UInt32HelperTemplate, "UInt32Helper.go");
simple_type_template!(UInt64HelperTemplate, "UInt64Helper.go");
simple_type_template!(Float32HelperTemplate, "Float32Helper.go");
simple_type_template!(Float64HelperTemplate, "Float64Helper.go");
simple_type_template!(StringHelperTemplate, "StringHelper.go");
simple_type_template!(BytesHelperTemplate, "BytesHelper.go");
simple_type_template!(TimestampHelperTemplate, "TimestampHelper.go");
simple_type_template!(DurationHelperTemplate, "DurationHelper.go");

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "ErrorTemplate.go")]
struct ErrorTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    ci: &'a ComponentInterface,
    e: &'r Enum,
    #[allow(dead_code)]
    type_name: &'r str,
    ffi_converter_name: &'r str,
    ffi_converter_instance: &'r str,
    ffi_destroyer_name: &'r str,
    canonical_type_name: &'r String,
}
impl_type_template_helpers!(ErrorTypeTemplate);

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "EnumTemplate.go")]
struct EnumTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    ci: &'a ComponentInterface,
    name: &'r str,
    type_name: &'r str,
    ffi_converter_name: &'r str,
    ffi_converter_instance: &'r str,
    ffi_destroyer_name: &'r str,
}
impl_type_template_helpers!(EnumTypeTemplate);

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "OptionalTemplate.go")]
struct OptionalTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    ci: &'a ComponentInterface,
    inner_type: &'r Type,
    type_name: &'r str,
    ffi_converter_name: &'r str,
    ffi_converter_instance: &'r str,
    ffi_destroyer_name: &'r str,
    #[allow(dead_code)]
    canonical_type_name: &'r str,
}
impl_type_template_helpers!(OptionalTypeTemplate);

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "ObjectTemplate.go")]
struct ObjectTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    config: &'a Config,
    ci: &'a ComponentInterface,
    name: &'r str,
    type_name: &'r str,
    ffi_converter_name: &'r str,
    ffi_converter_instance: &'r str,
    #[allow(dead_code)]
    ffi_destroyer_name: &'r str,
    canonical_type_name: &'r str,
}
impl_type_template_helpers!(ObjectTypeTemplate);

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "RecordTemplate.go")]
struct RecordTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    ci: &'a ComponentInterface,
    name: &'r str,
    type_name: &'r str,
    ffi_converter_name: &'r str,
    ffi_converter_instance: &'r str,
    ffi_destroyer_name: &'r str,
}
impl_type_template_helpers!(RecordTypeTemplate);

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "SequenceTemplate.go")]
struct SequenceTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    ci: &'a ComponentInterface,
    inner_type: &'r Type,
    type_name: &'r str,
    ffi_converter_name: &'r str,
    ffi_converter_instance: &'r str,
    ffi_destroyer_name: &'r str,
    #[allow(dead_code)]
    canonical_type_name: &'r str,
}
impl_type_template_helpers!(SequenceTypeTemplate);

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "MapTemplate.go")]
struct MapTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    ci: &'a ComponentInterface,
    key_type: &'r Type,
    value_type: &'r Type,
    type_name: &'r str,
    ffi_converter_name: &'r str,
    ffi_converter_instance: &'r str,
    ffi_destroyer_name: &'r str,
    #[allow(dead_code)]
    canonical_type_name: &'r str,
}
impl_type_template_helpers!(MapTypeTemplate);

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "CallbackInterfaceTemplate.go")]
struct CallbackInterfaceTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    config: &'a Config,
    ci: &'a ComponentInterface,
    name: &'r str,
    #[allow(dead_code)]
    type_name: &'r str,
    ffi_converter_name: &'r str,
    ffi_converter_instance: &'r str,
    ffi_destroyer_name: &'r str,
    canonical_type_name: &'r str,
}
impl_type_template_helpers!(CallbackInterfaceTypeTemplate);

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "CustomTypeTemplate.go")]
struct CustomTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    ci: &'a ComponentInterface,
    config: &'a Config,
    name: &'r String,
    builtin: &'r Box<Type>,
    #[allow(dead_code)]
    type_name: &'r str,
    ffi_converter_name: &'r str,
    ffi_converter_instance: &'r str,
    ffi_destroyer_name: &'r str,
    canonical_type_name: &'r str,
}
impl_type_template_helpers!(CustomTypeTemplate);

#[derive(Template)]
#[template(syntax = "go", escape = "none", path = "ExternalTemplate.go")]
struct ExternalTypeTemplate<'r, 'a> {
    ctx: &'r TypeRenderer<'a>,
    ci: &'a ComponentInterface,
    type_: &'r Type,
}
impl_type_template_helpers!(ExternalTypeTemplate);

macro_rules! render_simple {
    ($out:expr, $tmpl:ident, $ctx:expr, $names:expr) => {{
        $tmpl {
            ctx: $ctx,
            type_name: &$names.type_name,
            ffi_converter_name: &$names.ffi_converter_name,
            ffi_converter_instance: &$names.ffi_converter_instance,
            ffi_destroyer_name: &$names.ffi_destroyer_name,
            canonical_type_name: &$names.canonical_type_name,
        }
        .render_into($out)?;
    }};
}

impl<'a> TypeRenderer<'a> {
    pub fn render(&self) -> askama::Result<String> {
        let mut out = String::new();
        let ci = self.ci;

        for type_ in ci.iter_local_types() {
            let names = TypeNames::for_type(type_, ci);
            match type_ {
                Type::Boolean => render_simple!(&mut out, BooleanHelperTemplate, self, names),
                Type::Int8 => render_simple!(&mut out, Int8HelperTemplate, self, names),
                Type::Int16 => render_simple!(&mut out, Int16HelperTemplate, self, names),
                Type::Int32 => render_simple!(&mut out, Int32HelperTemplate, self, names),
                Type::Int64 => render_simple!(&mut out, Int64HelperTemplate, self, names),
                Type::UInt8 => render_simple!(&mut out, UInt8HelperTemplate, self, names),
                Type::UInt16 => render_simple!(&mut out, UInt16HelperTemplate, self, names),
                Type::UInt32 => render_simple!(&mut out, UInt32HelperTemplate, self, names),
                Type::UInt64 => render_simple!(&mut out, UInt64HelperTemplate, self, names),
                Type::Float32 => render_simple!(&mut out, Float32HelperTemplate, self, names),
                Type::Float64 => render_simple!(&mut out, Float64HelperTemplate, self, names),
                Type::String => render_simple!(&mut out, StringHelperTemplate, self, names),
                Type::Bytes => render_simple!(&mut out, BytesHelperTemplate, self, names),
                Type::Timestamp => render_simple!(&mut out, TimestampHelperTemplate, self, names),
                Type::Duration => render_simple!(&mut out, DurationHelperTemplate, self, names),
                Type::Enum { name, .. } => {
                    let e = ci.get_enum_definition(name).expect("missing enum");
                    if ci.is_name_used_as_error(name) {
                        ErrorTypeTemplate {
                            ctx: self,
                            ci,
                            e,
                            type_name: &names.type_name,
                            ffi_converter_name: &names.ffi_converter_name,
                            ffi_converter_instance: &names.ffi_converter_instance,
                            ffi_destroyer_name: &names.ffi_destroyer_name,
                            canonical_type_name: &names.canonical_type_name,
                        }
                        .render_into(&mut out)?;
                    } else {
                        EnumTypeTemplate {
                            ctx: self,
                            ci,
                            name,
                            type_name: &names.type_name,
                            ffi_converter_name: &names.ffi_converter_name,
                            ffi_converter_instance: &names.ffi_converter_instance,
                            ffi_destroyer_name: &names.ffi_destroyer_name,
                        }
                        .render_into(&mut out)?;
                    }
                }
                Type::Optional { inner_type } => {
                    OptionalTypeTemplate {
                        ctx: self,
                        ci,
                        inner_type,
                        type_name: &names.type_name,
                        ffi_converter_name: &names.ffi_converter_name,
                        ffi_converter_instance: &names.ffi_converter_instance,
                        ffi_destroyer_name: &names.ffi_destroyer_name,
                        canonical_type_name: &names.canonical_type_name,
                    }
                    .render_into(&mut out)?;
                }
                Type::Object { name, .. } => {
                    ObjectTypeTemplate {
                        ctx: self,
                        config: self.config,
                        ci,
                        name,
                        type_name: &names.type_name,
                        ffi_converter_name: &names.ffi_converter_name,
                        ffi_converter_instance: &names.ffi_converter_instance,
                        ffi_destroyer_name: &names.ffi_destroyer_name,
                        canonical_type_name: &names.canonical_type_name,
                    }
                    .render_into(&mut out)?;
                }
                Type::Record { name, .. } => {
                    RecordTypeTemplate {
                        ctx: self,
                        ci,
                        name,
                        type_name: &names.type_name,
                        ffi_converter_name: &names.ffi_converter_name,
                        ffi_converter_instance: &names.ffi_converter_instance,
                        ffi_destroyer_name: &names.ffi_destroyer_name,
                    }
                    .render_into(&mut out)?;
                }
                Type::Sequence { inner_type } => {
                    SequenceTypeTemplate {
                        ctx: self,
                        ci,
                        inner_type,
                        type_name: &names.type_name,
                        ffi_converter_name: &names.ffi_converter_name,
                        ffi_converter_instance: &names.ffi_converter_instance,
                        ffi_destroyer_name: &names.ffi_destroyer_name,
                        canonical_type_name: &names.canonical_type_name,
                    }
                    .render_into(&mut out)?;
                }
                Type::Map {
                    key_type,
                    value_type,
                } => {
                    MapTypeTemplate {
                        ctx: self,
                        ci,
                        key_type,
                        value_type,
                        type_name: &names.type_name,
                        ffi_converter_name: &names.ffi_converter_name,
                        ffi_converter_instance: &names.ffi_converter_instance,
                        ffi_destroyer_name: &names.ffi_destroyer_name,
                        canonical_type_name: &names.canonical_type_name,
                    }
                    .render_into(&mut out)?;
                }
                Type::CallbackInterface { name, .. } => {
                    CallbackInterfaceTypeTemplate {
                        ctx: self,
                        config: self.config,
                        ci,
                        name,
                        type_name: &names.type_name,
                        ffi_converter_name: &names.ffi_converter_name,
                        ffi_converter_instance: &names.ffi_converter_instance,
                        ffi_destroyer_name: &names.ffi_destroyer_name,
                        canonical_type_name: &names.canonical_type_name,
                    }
                    .render_into(&mut out)?;
                }
                Type::Custom { name, builtin, .. } => {
                    CustomTypeTemplate {
                        ctx: self,
                        ci,
                        config: self.config,
                        name,
                        builtin,
                        type_name: &names.type_name,
                        ffi_converter_name: &names.ffi_converter_name,
                        ffi_converter_instance: &names.ffi_converter_instance,
                        ffi_destroyer_name: &names.ffi_destroyer_name,
                        canonical_type_name: &names.canonical_type_name,
                    }
                    .render_into(&mut out)?;
                }
            }
            out.push('\n');
        }

        for type_ in ci.iter_external_types() {
            ExternalTypeTemplate {
                ctx: self,
                ci,
                type_,
            }
            .render_into(&mut out)?;
        }

        Ok(out)
    }
}
