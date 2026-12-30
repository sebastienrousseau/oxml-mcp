#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# A full session: initialise, list the tools, then call each one.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

call_raw "initialize reports the MCP protocol version" \
  "$INITIALIZE" \
  -- '"protocolVersion":"2025-11-25"'

# A client pinned to the older revision is answered in it.
call_raw "initialize answers an older client in its own revision" \
  '{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"old","version":"0"}}}' \
  -- '"protocolVersion":"2024-11-05"'

# The stateless revision has no handshake: a request carries its
# protocol version in `_meta`, and `server/discover` says what the
# server speaks.
call_raw "server/discover lists the revisions the server speaks" \
  '{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}' \
  -- '"2026-07-28"'

for tool in xml_check xml_format xml_inspect xml_query xml_validate; do
  call "tools/list advertises $tool" \
    '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
    "\"name\":\"$tool\""
done

call "every tool declares an outputSchema" \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  '"outputSchema"'

call "every tool is annotated read-only" \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  '"readOnlyHint":true'

# Call xml_inspect first: a model that knows the element names writes a
# query that works, and one that guesses writes `//item` against a
# document whose elements are called something else.
call "xml_inspect summarises the shape" \
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"xml_inspect","arguments":{"xml":"<r><t>x</t></r>"}}}' \
  'Root element: r'

call "xml_inspect returns the shape as structured content too" \
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"xml_inspect","arguments":{"xml":"<r><t>x</t></r>"}}}' \
  '"structuredContent":{"elements":{"r":1,"t":1}'

call "xml_query returns one value per line" \
  '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"xml_query","arguments":{"xml":"<r><t>Dune</t><t>Germinal</t></r>","xpath":"//t"}}}' \
  'Dune\nGerminal'

# The reason the tool exists: a number, rather than the model counting
# elements it can see and approximating.
call "xml_query evaluates count() to a number" \
  '{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"xml_query","arguments":{"xml":"<r><t>a</t><t>b</t><t>c</t></r>","xpath":"count(//t)"}}}' \
  '"text":"3"'

call "xml_check accepts a well-formed document" \
  '{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"xml_check","arguments":{"xml":"<a/>"}}}' \
  'well-formed'

call "a successful call is not an error" \
  '{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"xml_check","arguments":{"xml":"<a/>"}}}' \
  '"isError":false'

# Python's json.dumps escapes non-ASCII by default, so an emoji arrives
# as an escaped surrogate pair. Rejecting those broke every Python
# client that sent one.
call "an escaped surrogate pair is accepted" \
  '{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"xml_query","arguments":{"xml":"<r><t>😀</t></r>","xpath":"//t"}}}' \
  '"isError":false'

# Namespaces. A prefix resolves against bindings sent with the query,
# not against the document, so an unbound one is an error rather than a
# silent match on the local part.
call "xml_inspect reports the namespaces a document uses" \
  '{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"xml_inspect","arguments":{"xml":"<r xmlns:m=\"urn:u\"><m:item>ns</m:item></r>"}}}' \
  'urn:u'

call "a bound prefix selects only that namespace" \
  '{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"xml_query","arguments":{"xml":"<r xmlns:m=\"urn:u\"><m:item>ns</m:item><item>plain</item></r>","xpath":"//m:item","namespaces":{"m":"urn:u"}}}}' \
  '"text":"ns"'

call "an unbound prefix says which argument to use" \
  '{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"xml_query","arguments":{"xml":"<r xmlns:m=\"urn:u\"><m:item>ns</m:item></r>","xpath":"//m:item"}}}' \
  'xml_inspect'

finish
