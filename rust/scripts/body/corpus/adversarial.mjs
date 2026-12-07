/**
 * The adversarial half of the body renderer's corpus (issue #19): bodies
 * chosen to break a port, not to look like posts. make-vectors.mts renders
 * each with the original and records what it says.
 *
 * Three parts: bodies written by hand, each for one thing a second
 * implementation gets wrong; the same bodies under the options a write path
 * can pass; and a seeded generator that glues fragments together, because the
 * bugs of a markdown port live where two constructs meet. The generator is
 * deterministic (a fixed-seed PRNG), so the corpus is the same on every run.
 */

/** What a write path can hand the renderer, all at once. */
const FULL = {
  mentions: [
    { id: 42, name: "Anna Nielsen" },
    { id: 7, name: null },
    { id: 8, name: "   " },
    { id: 9, name: "Bo & <i>Co</i> \"x\"" },
    { id: 10, name: "  Lisa   Marie  Holm " },
    { id: 9007199254740991, name: "Største Id" },
    { id: 42, name: "Anna Anden" },
  ],
  customEmoji: {
    $map: [
      ["sol", "/theta/media/9"],
      ["a-b_c", "https://cdn.example.com/e.png?x=1&y=2"],
      ["00", "/theta/media/10"],
      ["ond", "javascript:alert(1)"],
    ],
  },
  mentionsEveryone: true,
};

const hand = [
  // --- empty and whitespace --------------------------------------------------
  "", " ", "\n", "\n\n\n", "\t", "   \n   ", "\u00a0", "\ufeff", "\u2028", "\u0085", "\u200b", "a\u00a0", "\r\n", "\r", "a\r\nb\rc\nd",
  "\0", "a\0b", " a ", "a  \nb", "a   \nb", "a \nb", "a\\\nb", "a\\", "\\", "a\n \n b",
  // --- paragraphs, breaks, headings, rules -------------------------------------
  "linje et\nlinje to\n\nny paragraf", "# H1\n## H2\n### H3\n#### H4\n##### H5\n###### H6\n####### H7", "#ikke overskrift", "# ", "#", "# a #", "# a ##  ", "# a\\#", "#\ta",
  "Titel\n=====\n\nUnder\n-----", "a\n=", "a\n-", "a\n- ", "a\nb\n===", "   a\n   ===", "    a\n===", "a\n   ---   ", "a\n----\nb",
  "---", "***", "___", "- - -", " *  *  *", "--", "-- -", "----\n", "_ _ _ _", "*-*", "a\n***\nb", "+++",
  // --- emphasis ------------------------------------------------------------------
  "*a*", "**a**", "***a***", "_a_", "__a__", "___a___", "*a", "a*", "**a", "a**", "* a *", "a * b * c", "a*b*c", "a_b_c", "_a_b", "a__b__c",
  "*a **b** c*", "**a *b* c**", "*a **b* c**", "**a *b** c*", "***a** b*", "***a* b**", "*a**b**c*", "****a****", "*****a*****", "**a*b*c**",
  "*(a)*", "*a.*b", "\"*a*\"", "'*a*'", "(*a*)", "*a*b*", "**a**b**", "_a__b_", "*a _b* c_", "~~a~~", "~a~", "~~~a~~~", "~~a~", "~~a ~~", "~~ a~~", "a~~b~~c",
  "~~*a*~~", "*~~a~~*", "~~a *b~~ c*", "~~~~a~~~~", "~~~~~a~~~~~", "~~a~~~", "**~~a**~~", "*a*~~b~~_c_", "æ*ø*å", "é_è_ê", "*😀*", "😀*a*😀", "_😀_a", "a_😀_", "𝒜*a*𝒜", "*a*𝒜", "—*a*—", "«*a*»", "€*a*", "*a*€", "a*\"b\"*c",
  "<ins>a</ins>", "***<ins>a</ins>***", "<ins>a", "a</ins>", "<ins>a *b</ins> c*", "<ins><ins>a</ins></ins>", "<ins>`a</ins>`", "<ins></ins>", "<INS>a</INS>", "<ins>a\nb</ins>", "<ins>a</ins><ins>b</ins>", "[<ins>a</ins>](https://a.dk)", "<ins>[a](https://a.dk)</ins>", "<ins>@[42]</ins>",
  // --- code -------------------------------------------------------------------------
  "`a`", "``a``", "` a `", "`  a  `", "` `", "`  `", "`a``b`", "``a`b``", "`a\nb`", "`a", "a`", "```a```", "`*a*`", "`<b>`", "`&amp;`", "`a\\`", "\\`a`",
  "```\nkode\n```", "```js\nlet a = 1 < 2;\n```", "~~~\nkode\n~~~", "```\nuafsluttet", "````\n```\n````", "``` js extra\nx\n```", "```j\\&amp;s\nx\n```", "```a`b\nx\n```", "~~~a`b\nx\n~~~",
  "    indrykket kode\n\n    mere", "\tindrykket", "a\n    ikke kode", "```\n\n```", "```\n```", "   ```\n   a\n  b\n   ```", "```&#x6a;s\nx\n```", "```  \nx\n```", "```\n<script>alert(1)</script>\n```", "```:sol:\n:sol: @[42]\n```",
  // --- lists ----------------------------------------------------------------------------
  "- a\n- b", "* a\n* b", "+ a\n+ b", "- a\n* b", "1. a\n2. b", "1) a\n2) b", "1. a\n1) b", "15. a\n16. b", "0. a", "007. a", "1234567890. a", "123456789. a", "-a", "1.a", "- ", "-", "1.", "1. ",
  "- a\n\n- b", "- a\n  - b\n    - c\n      - d", "- a\n\n  b\n- c", "- a\n\n      kode", "1. a\n   2. b", "- a\n> b", "- > a", "> - a\n> - b", "- # a", "- ```\n  kode\n  ```", "- a\n-\n- c", "- \n  a", "-\n\n  a",
  "a\n- b", "a\n1. b", "a\n2. b", "a\n-", "- a\n b", "- a\n  b", "-   a\n    b", "-     a", "-\ta", "1.\ta", " - a\n  - b\n   - c\n    - d", "- [ ] opgave\n- [x] færdig", "10. a\n9. b", "- a\n\n\n- b", "* * *\n* a", "- a\n- b\n\n\nc",
  "1. a\n\n   b\n\n2. c", "- a\n  ---\n- b", "- a\n---", "- - - a", "- 1. a", "1. - a\n   - b", "-  a\n\n   b", "2. a\n3. b\n\nx\n\n5. c",
  // --- blockquotes --------------------------------------------------------------------------
  "> a", ">a", "> a\nb", "> a\n> b", "> a\n\n> b", "> > a", ">>> a", "> a\n>\n> b", ">", "> ", ">\n", "> # a\n> - b", "> ```\n> kode\n> ```", "> a\n- b", "a\n> b", "   > a", "    > a", ">\ta", "> a\n    b", "> - a\nb", "> 1. a\n>\n>    b",
  // --- links and images --------------------------------------------------------------------------
  "[a](https://example.com)", "[a](http://example.com \"titel\")", "[a](https://example.com 'ti\"tel')", "[a](https://example.com (titel))", "[a](<https://example.com/a b>)", "[a]( https://example.com )", "[a]()", "[a](<>)", "[]()", "[](https://a.dk)", "[a](b)", "[a](/grupper/x)", "[a](#frag)", "[a](?q=1)", "[a](//example.com)", "[a](www.example.dk)", "[a](mailto:a@example.dk)", "[a](MAILTO:a@example.dk)",
  "[a](javascript:alert(1))", "[a](JAVASCRIPT:alert(1))", "[a]( javascript:alert(1))", "[a](java\tscript:alert(1))", "[a](vbscript:x)", "[a](file:///etc/passwd)", "[a](data:text/html,x)", "[a](data:image/png;base64,AAAA)", "![a](data:image/gif;base64,AAAA)", "[a](ftp://example.com)", "[a](tel:+4512345678)", "[a](sms:1)", "[a](upload://abc.png)", "![a](upload://abc.png)", "[a](UPLOAD://abc.png) b", "[![a](upload://x.png)](https://a.dk)", "[a ![b](https://a.dk/b.png) c](upload://x)", "[a](geo:1,2)", "[a](x:y)", "[a](1:2)", "[a](a.b:c)", "[a](http:example)", "[a](http:/example)", "[a](https://)", "[a](https://exa mple.com)", "[a](https://example.com/a(b)c)", "[a](https://example.com/a(b)", "[a](https://example.com/a\\)b)", "[a](https://example.com/æøå?q=é#ü)", "[a](https://bücher.de/x)", "[a](https://xn--bcher-kva.de/)", "[a](https://EXAMPLE.com/A%20b%zz%C3%A6)", "[a](https://example.com/\"x\"<y>)", "[a](https://example.com:8080/x)", "[a](https://u:p@example.com/)", "[a](https://[::1]:80/x)", "[a](http://[" + "a".repeat(300) + "]/x)", "![a](http://[" + "a".repeat(300) + "]/x)", "<http://[" + "a".repeat(300) + "]/x>", "http://[" + "a".repeat(300) + "]/x", "[a](http://[]/x)", "[a](http://[/x)", "[a](http://]/x)", "[a](http://" + "a".repeat(300) + ".dk/x)", "[a](//[" + "æ".repeat(200) + "])", "[a](x://[" + "😀".repeat(130) + "]:1)", "[a](http://a.dk/&amp;x&copy;)", "[a](\\(x\\))", "[a](x 'y' z)", "[a](x\ny)", "[a](<x\ny>)", "[a]\n(b)", "[a] (b)",
  "[a*b](c)*", "*[a*](b)", "[a [b](c) d](e)", "[a ![b](c) d](e)", "[a `]` b](c)", "[a\\]b](c)", "[a]b](c)", "[[a]](b)", "[a](b)[c](d)", "[a](b \"c\"\"d\")", "[a]: https://example.com\n\n[a]", "[a]: https://example.com \"T\"\n\n[a] og [b][a] og [a][] og [A]", "[a]: <b c>\n[a]", "[ẞ]: /x\n\n[SS] [ß] [ẞ]", "[a]:\n /x\n 't\n u'\n\n[a]", "[a]: /x 't' u\n\n[a]", "[a]: javascript:x\n\n[a]", "[a]: /x\n[a]: /y\n\n[a]", "[a\nb]: /x\n\n[a b]", "> [a]: /x\n\n[a]", "- [a]: /x\n\n[a]", "[a][b]", "[a] [b]", "[]: /x\n\n[]", "[a]: /x\nb", "[a]:", "[a]: ",
  "![a](https://example.com/a.png)", "![](https://example.com/a.png)", "![a *b* `c` [d](e) ![f](g)](https://example.com/a.png \"t\")", "![a](/theta/media/9)", "![a](x.png)", "![a](//example.com/a.png)", "![a](mailto:x@y.dk)", "![a]()", "!\\[a](b)", "![a](javascript:x)", "a ![b](https://a.dk/b.png) c", "![a](https://a.dk/a.png)\n![b](https://a.dk/b.png)", "*a ![b](https://a.dk/b.png) c*", "[a ![b](https://a.dk/b.png) c](https://d.dk)", "[![b](https://a.dk/b.png)](https://d.dk)", "**[a ![b](https://a.dk/b.png)](https://d.dk) c**", "# ![a](https://a.dk/a.png) b", "- ![a](https://a.dk/a.png)", "> a ![b](https://a.dk/b.png)", "[ ![b](https://a.dk/b.png) ](https://d.dk)", "[a\n![b](https://a.dk/b.png)\nc](https://d.dk)", "![a\nb](https://a.dk/b.png)", "![a][r]\n\n[r]: https://a.dk/r.png 'T'", "![&amp; \\* <x>](https://a.dk/a.png)", "~~![a](https://a.dk/a.png)~~", "<ins>![a](https://a.dk/a.png) b</ins>", "[x](ftp://a.dk) ![y](ftp://a.dk/y.png) [![z](https://a.dk/z.png)](ftp://a.dk)", "[![z](ftp://a.dk/z.png)](https://a.dk)", "![a]( https://a.dk/a.png 't' )",
  // --- autolinks and linkify -------------------------------------------------------------------------
  "<https://example.com>", "<http://example.com/a b>", "<mailto:a@example.com>", "<a@example.com>", "<a@b>", "<javascript:alert(1)>", "<x:y>", "<ab:>", "<a:b>", "<https://example.com/æ?q=<>", "<ftp://example.com>", "<HTTPS://EXAMPLE.COM>", "<a+b@example.co.uk>", "<https://bücher.de>", "<irc://x>", "<made-up-scheme://x>", "<https://example.com/\\[x>",
  "https://example.com", "http://example.com/a?b=c&d=e#f", "se https://example.com.", "se https://example.com, og", "(https://example.com)", "https://example.com/a_(b)", "https://example.com/a)", "\"https://example.com\"", "'https://example.com'", "https://example.com/a'b", "https://example.com/a\"b", "https://example.com!", "https://example.com?", "https://example.com/a...b", "https://example.com/a..", "https://example.com:8080/x", "https://example.com:99999/x", "https://u:p@example.com/x", "https://localhost/x", "http://127.0.0.1:4000/x", "https://[::1]/x", "https://example", "https://example.c", "https://a.b.c.d.e.dk/x", "https://example.com/æøå", "https://bücher.de/", "https://例え.jp/パス", "https://example.com/😀", "https://example.com/a*b*c", "https://example.com/**a**", "https://example.com/_a_", "*https://example.com*", "**https://example.com**", "_https://example.com_", "https://example.com/a~~b~~", "https://example.com/a`b`", "https://example.com/[a]", "https://example.com/{a}", "https://example.com/<a>", "https://example.com/a|b", "https://example.com/a\\b", "https://example.com/a;b", "https://example.com/a,b", "https://example.com/a,", "https://example.com/a;", "https://example.com/a-", "https://example.com/a--b", "https://example.com/-", "https://-example.com", "https://example-.com", "https://exa_mple.com", "https://example.com_", "http://a", "http://a.", "http://.a", "http://", "http:// a", "HTTP://EXAMPLE.COM/A", "hTtPs://ExAmPlE.cOm", "xhttps://example.com", "x-https://example.com", "a.https://example.com", "ftp://example.com/x", "FTP://EXAMPLE.COM", "//example.com/x", "://example.com", "a://b.dk", "ws://example.com", "git+ssh://example.com/x", "mailto:a@example.com", "MAILTO:a@example.com", "mailto:a@example", "mailto:@example.com", "tel:+4512345678", "javascript://example.com/%0aalert(1)", "data://example.com", "file://example.com/x", "vbscript://example.com", "upload://abc.png", "https://example.com/a%20b%2", "https://example.com/%", "https://example.com/%zz", "https://example.com/%C3%A6%F0%9F%98%80%FF", "https://example.com/?a=1&amp;b=2", "https://example.com/#a#b", "https://example.com/a:b@c", "https://example.com//a//b", "https://example.com/a?b?c", "https://www.example.com.", "https://example.com/.", "https://example.com/a.b.", "https://example.com/a!b!", "https://example.com/a!!", "https://xn--bcher-kva.de/", "https://xn--/", "https://xn--a.dk", "https://XN--BCHER-KVA.DE", "https://a.xn--zz-zz", "http://example.com\\x", "http://a.dk/\u00a0x", "http://a.dk/x\u2028y", "http://a.dk\u3000x", "http://ａ.dk", "http://a。dk", "http://a.dk/｜x", "http://a.dk/x｜y", "｜http://a.dk", "http://user@a.dk", "http://us/er@a.dk", "http://us[er@a.dk", "http://😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀@a.dk", "http://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.dk", "http://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.dk/x",
  "example.com", "example.dk", "www.example.dk", "www.example", "www.example.xyz", "example.xyz", "example.io/a", "a.co", "a.co.uk", "sub.example.org/sti?x=1", "example.dk.", "example.dk,", "example.dk!", "(example.dk)", "[example.dk]", "example.dk/a(b)", "EXAMPLE.DK", "Example.Dk/Sti", "exa_mple.dk", "-example.dk", "example-.dk", "example.dk-", "example.dkx", "example.dk1", "example.dk_", "example.dk:80", "example.dk:80/x", "example.dk:x", "1.2.3.4", "1.2.3.4/x", "256.1.1.1", "http://1.2.3.4", "localhost", "localhost:4000", "localhost/x", "rapport.pdf", "etc.", "a.b", "f.eks. sådan", "kl. 10.30", "10:00-21:00", "v1.2.com", "æøå.dk", "bücher.de", "例え.com", "xn--bcher-kva.de", "a.xn--p1ai", "рф.рф", "a.рф", "😀.dk", "a😀b.dk", "a.dk😀", "😀a.dk", "a.dk/😀", "x.onion", "a.gov", "a.fi", "a.fr", "a.me", "a.tv", "a.ru", "a.cn", "a.us", "a.uk", "a.de", "a.se", "a.no", "a.nu", "a.eu", "a.app", "a.dev", "a.info", "a.net/", "a.org?x", "a.com#x", "a.com:99999", "a..com", ".a.com", "a.com.", "a.com..", "a.com...", "$a.com", "+a.com", "=a.com", "^a.com", "`a.com", "|a.com", "<a.com", ">a.com", "_a.com", "@a.com", "/a.com", ":a.com", ".a.com", "-a.com", "\"a.com\"", "'a.com'", "«a.com»", "„a.com“", "a.com/x'y", "a.com/'x'", "a.com/\"x\"", "a.com/[x]", "a.com/{x}", "a.com/(x)", "a.com/x)", "a.com/[x", "a.com/x..y", "a.com/x...", "a.com/x-y", "a.com/x--y", "a.com/x---y", "a.com/x,y", "a.com/x;y", "a.com/x!y", "a.com/x?y", "a.com/x??", "a.com/x.", "a.com/x,", "a.com/x;", "a.com/x!", "a.com/x?", "a.com/x-", "a.com/x'", "a.com/x\"", "se a.com og b.dk samt c.org.", "a.com b.com\nc.com", "a.com<b.com>c.com", "a.dk/_x_", "_a.dk_", "*a.dk*", "**a.dk/x**", "~~a.dk~~", "`a.dk`", "[a.dk](https://b.dk)", "[x](https://b.dk) a.dk", "a.dk [x](https://b.dk) c.dk", "<a.dk>", "<https://a.dk> b.dk", "a.dk\\_x", "\\a.dk", "a\\.dk", "&amp;a.dk", "a.dk&amp;", "&#64;a.dk", "a&#46;dk", "a.dk/&lt;x&gt;",
  "a@example.com", "a@example.dk", "a@example.xyz", "a@b", "a@b.c", "a.b+c@example.co.uk", "A@EXAMPLE.COM", "\"a\"@example.com", "(a@example.com)", "<a@example.com", "a@example.com>", "mail a@example.com.", "a@example.com,b@example.dk", "a@@example.com", "@a@example.com", "a@example.com/x", "a@example.com:80", "a@1.2.3.4", "a@localhost", "æ@example.com", "a@æøå.dk", "a@bücher.de", "a_b@example.com", "-a@example.com", ".a@example.com", "a.@example.com", "a..b@example.com", "a;b@example.com", "a:b@example.com", "a=b@example.com", "a&b@example.com", "a$b@example.com", "a,b@example.com", "a!b@example.com", "x a@example.com y b@example.dk z", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa@example.com", "a@example.com?subject=x", "mailto:a@example.com?subject=x", "*a@example.com*", "_a@example.com_", "a_@example.com_", "a@example.com @[42]", "@[42]@example.com", "a@[42].com",
  // --- raw HTML, scripts, entities ----------------------------------------------------------------------
  "<script>alert(1)</script>", "<img src=x onerror=alert(1)>", "<b>fed</b>", "<a href=\"javascript:alert(1)\">x</a>", "<div>\nblok\n</div>", "<!-- kommentar -->", "<?php ?>", "<![CDATA[x]]>", "<br>", "<br/>", "a<br>b", "<p>a</p>", "<iframe src=\"https://example.com\"></iframe>", "<svg onload=alert(1)>", "<style>p{color:red}</style>", "</p>", "<", ">", "a < b > c", "a<b", "a>b", "<>", "< a >", "<a", "<a href='x'>", "<A HREF=x>", "<x-y>", "1 < 2 && 3 > 2", "\"><script>alert(1)</script>", "'><img src=x>", "<scr<script>ipt>", "<<a>>", "&lt;script&gt;", "&amp;lt;script&amp;gt;", "&#60;script&#62;", "&#x3c;script&#x3e;",
  "&amp;", "&lt;", "&gt;", "&quot;", "&apos;", "&nbsp;", "&copy;", "&AElig;", "&aelig;", "&Aelig;", "&ouml;", "&hellip;", "&notanentity;", "&amp", "&", "&;", "&#;", "&#x;", "&#35;", "&#x23;", "&#X23;", "&#0;", "&#00000000;", "&#1234567;", "&#12345678;", "&#x10FFFF;", "&#x110000;", "&#xD800;", "&#xFFFF;", "&#xFFFE;", "&#9;", "&#10;", "&#31;", "&#127;", "&#128;", "&#159;", "&#160;", "&#xFDD0;", "&#128512;", "&#x1F600;", "&#x1f600", "&ngE;", "&NotEqualTilde;", "&nvlt;", "&fjlig;", "&ThickSpace;", "&bne;", "&AMP;", "&Amp;", "&lt&gt", "&ltx;", "&CounterClockwiseContourIntegral;", "&a1;", "&frac12;", "&frac34;", "&sup2;", "&there4;", "&there4", "a&amp;b&lt;c", "&amp;amp;", "\\&amp;", "&\\amp;", "`&amp;`", "[a](&amp;)", "[a](/x \"&amp;&quot;\")", "*&ast;a*", "&ast;a&ast;", "&#42;a&#42;", "&lowbar;a&lowbar;", "&#91;a&#93;(b)", "&grave;a&grave;", "&commat;[42]", "&#64;[42]", "&colon;sol&colon;",
  // --- escapes ----------------------------------------------------------------------------------------------
  "\\*a\\*", "\\_a\\_", "\\`a\\`", "\\[a\\](b)", "\\# a", "\\- a", "\\1. a", "1\\. a", "\\> a", "\\\\", "\\\\\\", "\\a", "\\æ", "\\😀", "\\ ", "a\\ b", "\\!\\\"\\#\\$\\%\\&\\'\\(\\)\\*\\+\\,\\-\\.\\/\\:\\;\\<\\=\\>\\?\\@\\[\\\\\\]\\^\\_\\`\\{\\|\\}\\~", "\\@[42]", "@\\[42]", "@[42\\]", "\\:sol:", ":sol\\:", "\\<ins>a</ins>", "<ins>a\\</ins>", "\\https://a.dk", "https\\://a.dk", "\\&amp;", "a\\\nb", "a\\\n", "\\\na", "*a\\**", "**a\\***", "`\\`", "\\~~a~~", "~\\~a~~",
  // --- smart quotes --------------------------------------------------------------------------------------------
  "\"a\"", "'a'", "\"a", "a\"", "'a", "a'", "det's", "'tis", "\"a 'b' c\"", "'a \"b\" c'", "\"a\" \"b\"", "\"\"", "''", "\"'\"", "'\"'", "\" a \"", "' a '", "a \" b", "a ' b", "6\" 7'", "5'10\"", "1\"\"", "\"*a*\"", "*\"a\"*", "**'a'**", "\"`a`\"", "\"[a](b)\"", "[\"a\"](b)", "\"a\nb\"", "\"a\n\nb\"", "'a\nb'", "\"a\\\nb\"", "(\"a\")", "[\"a\"]", "\"a\".", ".\"a\"", "a\"b\"c", "a'b'c", "\"😀\"", "😀\"a\"😀", "\"𝒜\"", "'😀'", "«\"a\"»", "\"æ\"", "—\"a\"—", "\"a\"—", "a—\"b\"", "\\\"a\\\"", "&quot;a&quot;", "\"&quot;\"", "'&apos;'", "\"a' b\" c'", "'a\" b' c\"", "\"a *b\" c*", "*a \"b* c\"", "\"a\"b\"c\"", "'''", "\"\"\"", "'\"'\"'\"", "rock 'n' roll", "'90erne", "O'Brien's \"x\"", "\"<ins>a</ins>\"", "<ins>\"a\"</ins>", "\"@[42]\"", "'@[42]'", "@[42]'s", "\":sol:\"", "\"https://a.dk\"", "'a.dk'", "\"a@b.dk\"", "- \"a\n- b\"", "> \"a\"\n\n\"b\"", "# \"a\" 'b'", "+- -- ... !!!! ???? ,, (c) (r) (tm) (p) +-", "a -- b --- c", "a...b",
  // --- mentions ----------------------------------------------------------------------------------------------------
  "@[42]", "@[42] hej", "hej @[42]", "hej @[42].", "hej @[42], og @[7]!", "(@[42])", "\"@[42]\"", "@[42]@[7]", "@[42]@[alle]", "@[alle]@[42]", "@[42] @[42]", "Hej@[42]", "på@[42]", "a_@[42]", "a@[42]", "1@[42]", "@@[42]", "_@[42]", "-@[42]", ".@[42]", "/@[42]", "😀@[42]", "\n@[42]", "*@[42]*", "**@[42]**", "~~@[42]~~", "_@[42]_", "`@[42]`", "```\n@[42]\n```", "    @[42]", "[@[42]](https://a.dk)", "[a](https://a.dk/@[42])", "https://a.dk/@[42]", "<https://a.dk/@[42]>", "![@[42]](https://a.dk/a.png)", "# @[42]", "- @[42]\n- @[7]", "> @[42]",
  "@[7]", "@[8]", "@[9]", "@[10]", "@[9007199254740991]", "@[9007199254740992]", "@[99999999999999999]", "@[1234567890123456]", "@[12345678901234567]", "@[0]", "@[00042]", "@[042]", "@[-42]", "@[+42]", "@[ 42]", "@[42 ]", "@[4 2]", "@[42.0]", "@[4e1]", "@[0x2a]", "@[٤٢]", "@[４２]", "@[]", "@[", "@[42", "@42", "@ [42]", "@[43]", "@[42]]", "@[[42]]", "@[42][x]", "@[42](x)", "@[42]: /x\n\n@[42]", "[42]: /x\n\n@[42]", "@[42\n]",
  "@[42|Anna]", "@[42|Anna Nielsen]", "@[42|Anna N]", "@[42|Nielsen]", "@[42|anna]", "@[42| Anna ]", "@[42|]", "@[42||]", "@[42|a|b]", "@[42|Anna\n]", "@[42|😀]", "@[42|Anna  Nielsen]", "@[10|Lisa]", "@[10|Lisa Marie]", "@[10|Lisa  Marie]", "@[10|Marie]", "@[10| Lisa]", "@[7|Bruger]", "@[7|Bruger 7]", "@[7|x]", "@[8|Bruger 8]", "@[9|Bo]", "@[9|Bo &]", "@[9|<i>]", "@[43|Anna]", "@[42|*Anna*]", "@[42|Anna]]", "@[42|" + "A".repeat(80) + "]", "@[42|" + "A".repeat(81) + "]", "@[42|" + "😀".repeat(40) + "]", "@[42|" + "😀".repeat(41) + "]", "*@[42|Anna]*", "@[42|Anna]@[10|Lisa]",
  "@[alle]", "@[alle] møde", "hej @[alle]!", "@[ALLE]", "@[Alle]", "@[alle ]", "@[alle|x]", "x@[alle]", "@@[alle]", "`@[alle]`", "*@[alle]*", "[@[alle]](https://a.dk)", "@[alle]@[alle]", "@alle", "@[all]", "@[allesammen]", "\\@[alle]", "<ins>@[alle]</ins>", "# @[alle]", "- @[alle]",
  "@niels", "@niels.", "@niels-", "@a.b-c_d", "hej @niels og @[42]", "@niels@[42]", "@niels_ @[42]_", "@_a_ @[42]", "@*a* @[42]", "mail@niels.dk", "@niels.dk", "@NIELS", "@æøå", "@1234", "@", "@ ", "@.", "@-", "@a..", "@@niels", "a@niels", "`@niels`", "[@niels](https://a.dk)", "@niels:sol:", "@a]", "@a[42]", "@a@[42]", "@a.@[42]", "@a-@[42]", "@https://a.dk @[42]", "@a.dk/@[42]", "@[42]@niels",
  // --- custom emoji ---------------------------------------------------------------------------------------------------
  ":sol:", "a :sol: b", ":sol::sol:", ":sol:sol:", "::sol::", ":sol", "sol:", ":SOL:", ":s ol:", ":a-b_c:", ":00:", ":ond:", ":ukendt:", "10:00-21:00", "kl. :00:", "a:sol:b", "*:sol:*", "**:sol:**", "`:sol:`", "```\n:sol:\n```", "[:sol:](https://a.dk)", "[a](https://a.dk/:sol:)", "https://a.dk/:sol:", "![:sol:](https://a.dk/a.png)", "# :sol:", "- :sol:", "> :sol:", ":sol:\n:sol:", "\\:sol:", ":sol\\:", "&colon;sol:", ":sol:@[42]", "@[42]:sol:", ":sol:.", "\":sol:\"", ":sol:'s", "<ins>:sol:</ins>", "~~:sol:~~", ":sol: ![a](https://a.dk/a.png) :sol:", ":::", "::", ":-:", ":_:", ":sol:a.dk", "a.dk:sol:", ":sol:https://a.dk",
  // --- unicode ----------------------------------------------------------------------------------------------------------
  "😀", "😀😀😀", "👩‍👩‍👧‍👦", "🇩🇰", "👍🏽", "e\u0301", "\u0301", "𝒜𝒷𝒸", "\ud83d\ude00".repeat(120), "æøå ÆØÅ", "ẞ ß ſ K", "İ ı", "ǅ ǆ", "ﬁ", "\u202eRTL\u202c", "\u200d", "\ufffd", "\ufffe", "\uffff", "\ud7ff\ue000", "a\u2029b", "a\u000bb", "a\u000cb", "\u001f", "\u007f", "\u0080", "\u009f", "a\tb", "\ta", "a\t", "a\u00a0\nb", "a \u00a0 b", "\u3000a\u3000", "\u2003*a*\u2003", "*\u00a0a\u00a0*", "*\u2003a*", "*a\u2003*", "a\u2003*b*", "**a**\u00a0b", "\u00a0# a", "\u00a0- a", "\u2028# a", "#\u00a0a", "-\u00a0a", ">\u00a0a", "1.\u00a0a",
  // --- long and repetitive ---------------------------------------------------------------------------------------------------
  "a".repeat(1500), "ord ".repeat(400), "*".repeat(300), "_".repeat(300), "*".repeat(400) + "a" + "*".repeat(400), "*".repeat(401) + "a" + "*".repeat(401), "~~".repeat(200) + "a" + "~~".repeat(200), "[".repeat(99) + "*".repeat(300) + "a" + "*".repeat(300) + "](b)".repeat(99), "`".repeat(300), "[".repeat(300), "]".repeat(300), "(".repeat(300), ">".repeat(300), "> ".repeat(120) + "a", "- ".repeat(120) + "a", "*a ".repeat(300), "**a".repeat(200), "[a](".repeat(100), "[".repeat(150) + "a" + "](b)".repeat(150), "![".repeat(120) + "a" + "](b)".repeat(120), "\"".repeat(1050), "'a ".repeat(1100), "@[42] ".repeat(60), ":sol:".repeat(60), "https://a.dk/" + "x".repeat(1200), "a.dk ".repeat(60), "a@b.dk ".repeat(60), "&amp;".repeat(500), "\\".repeat(301), "<ins>".repeat(100) + "a" + "</ins>".repeat(100), "<".repeat(500), "æ".repeat(900), "😀".repeat(400), "line\n".repeat(150), "\n".repeat(500) + "a", " ".repeat(1500) + "a", "- a\n".repeat(120), "1. a\n".repeat(120), ("  ".repeat(60) + "- a\n").repeat(3), "~".repeat(301), "~~a".repeat(200), "x".repeat(99) + " @[42] hale", "x".repeat(97) + "@[42]", "x".repeat(98) + " @[42|Anna] hale", "@[42] " + "x".repeat(200), "x".repeat(99) + "😀hale", "x".repeat(98) + "😀😀hale", "x ".repeat(160) + "😀 hale", "😀".repeat(160), ("æ".repeat(299)) + "😀x", "[a](" + "x".repeat(120) + ") hale " + "y".repeat(100), "![a](" + "x".repeat(120) + ")", "# " + "x".repeat(400), "> ".repeat(3) + "x ".repeat(200),
  // --- a little of everything -------------------------------------------------------------------------------------------------
  "# Møde *i aften*\n\nHej @[42] og @[alle] :sol:\n\n- punkt **et**\n- punkt `to`\n  1. under\n  2. punkt\n\n> citat fra \"Bo\"\n> over to linjer\n\n```js\nlet x = '<b>';\n```\n\nSe https://example.com/a?b=c og a@b.dk — eller [her](/grupper/x \"titel\").\n\n![billede](https://a.dk/b.png)\n\n---\n\nSlut & tak.",
  "Kære Robotten, hvad er klokken?", "Kære *Robot*, hej", "  Kære Robotten hej", "Kære\nRobotten", "![Kære Robotten](https://a.dk/a.png) hej", "Kære 😀 bot hej", "# Kære Robotten\n\nKære Robotten igen", "- Kære Robotten", "> Kære Robotten", "`Kære Robotten`", "Kære Robotten",
];

const cases = [];
for (const raw of hand) {
  cases.push({ raw });
  cases.push({ raw, options: FULL });
}

// The bot greeting: how far it reaches is the caller's count of UTF-16 units.
for (const raw of hand.filter((r) => r.includes("Kære"))) {
  for (const botAddressLength of [1, 4, 13, 14, 40]) {
    cases.push({ raw, options: { botAddressLength } });
    cases.push({ raw, options: { ...FULL, botAddressLength } });
  }
}
// A greeting longer than the first run fires on a later one, or never.
cases.push({ raw: "kort\n\nen længere paragraf her", options: { botAddressLength: 10 } });
cases.push({ raw: "[kort](https://a.dk) og mere tekst", options: { botAddressLength: 3 } });
cases.push({ raw: "😀😀 hej med dig", options: { botAddressLength: 4 } });
cases.push({ raw: "😀😀 hej med dig", options: { botAddressLength: 3 } });
cases.push({ raw: "*a* b", options: { botAddressLength: 2 } });
cases.push({ raw: "a", options: { botAddressLength: 0 } });
cases.push({ raw: "@[alle] og @[42]", options: { mentionsEveryone: false, mentions: [] } });
cases.push({ raw: "@[alle] og @[42]", options: { mentions: [{ id: 42 }] } });
cases.push({ raw: ":sol: og :a-b_c:", options: { customEmoji: { $map: [] } } });

// --- the generator -------------------------------------------------------------
function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const inlineFragments = [
  "a", "b", "ord", "æøå", "😀", "𝒜", " ", " ", " ", "  ", "\n", "\n", "  \n", "\\\n", "*", "*", "**", "**", "***", "_", "_", "__", "~~", "~", "`", "`", "``", "[", "]", "(", ")", "](", "](https://a.dk)", "](/x \"t\")", "![", "<", ">", "<ins>", "</ins>", "\"", "\"", "'", "'", "\\", "&", "&amp;", "&#42;", "&copy;", ";", ":", "::", ":sol:", ":a-b_c:", ":ukendt:", "@", "@[42]", "@[7]", "@[42|Anna]", "@[43]", "@[alle]", "@niels", "#", "!", "-", "--", ".", "..", ",", "?", "/", "//", "://", "http", "https://a.dk", "https://a.dk/x_y", "http://b.com/a(b)c", "a.dk", "www.a.com", "b.org/x", "a@b.dk", "mailto:", "<https://a.dk>", "<a@b.dk>", "<b>", "</b>", "<script>", "[r]", "[r][r]", "{", "}", "|", "+", "=", "$", "%", "^", "1", "10", "\t", "\u00a0", "—", "«", "»", "é", "ß", "(c)", "&lt;", "upload://x.png", "javascript:x", "![a](https://a.dk/a.png)", "[x](ftp://a.dk)",
];
const blockPrefixes = ["", "", "", "", "# ", "## ", "###### ", "- ", "- ", "* ", "+ ", "1. ", "2. ", "10) ", "> ", "> ", ">", "  ", "    ", "   - ", "  > ", "- > ", "> - ", "1. - ", "\t", "- [ ] ", "[r]: ", "```", "~~~", "---", "===", "***", " ", "- - ", "> > "];

function generate(seed, count) {
  const rnd = mulberry32(seed);
  const pick = (list) => list[Math.floor(rnd() * list.length)];
  const out = [];
  for (let n = 0; n < count; n++) {
    const lineCount = 1 + Math.floor(rnd() * (rnd() < 0.3 ? 8 : 3));
    const linesOut = [];
    for (let l = 0; l < lineCount; l++) {
      let line = pick(blockPrefixes);
      const fragments = Math.floor(rnd() * 9);
      for (let f = 0; f < fragments; f++) line += pick(inlineFragments);
      linesOut.push(line);
      if (rnd() < 0.2) linesOut.push("");
    }
    out.push(linesOut.join("\n"));
  }
  return out;
}

// The committed corpus is seed 19, 2000 bodies and half as many from the second generator below. To hunt for a disagreement
// the corpus does not hold yet, widen it for one run and point the Rust test
// at the result:
//
//   BODY_FUZZ_SEED=7 BODY_FUZZ_COUNT=50000 BODY_VECTORS_OUT=/tmp/hunt rust/scripts/body/make-vectors.sh
//   BODY_VECTORS_DIR=/tmp/hunt cargo test -p theta-server --lib body::tests
//
// and add what it finds to `hand` above.
const seed = Number(process.env.BODY_FUZZ_SEED ?? 19);
const count = Number(process.env.BODY_FUZZ_COUNT ?? 2000);
generate(seed, count).forEach((raw, i) => {
  cases.push(i % 3 === 0 ? { raw } : { raw, options: FULL });
});

// A second generator with no fragments at all: characters drawn one by one
// from an alphabet that is mostly syntax. It finds what the fragment list
// did not think of (tabs in list markers, runs of brackets, half-entities).
const soupAlphabet = [..."  \n\n\t*_~`[]()<>!#-+=.:;,'\"\\&@|/{}^$%0123456789ab xæ😀>-*_[]()\n "];
function soup(seed, count) {
  const rnd = mulberry32(seed);
  const out = [];
  for (let n = 0; n < count; n++) {
    const length = 1 + Math.floor(rnd() * 48);
    let raw = "";
    for (let i = 0; i < length; i++) raw += soupAlphabet[Math.floor(rnd() * soupAlphabet.length)];
    out.push(raw);
  }
  return out;
}
soup(seed + 1, Math.floor(count / 2)).forEach((raw, i) => {
  cases.push(i % 2 === 0 ? { raw } : { raw, options: FULL });
});

export { cases, FULL };
