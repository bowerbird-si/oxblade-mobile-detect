<?php

// Runs every case in ../cases through riverskies/laravel-mobile-detect and Mobile Detect, and writes
// ../fixtures/<group>.json with a provenance header. Run through `scripts/kit parity regenerate`, which
// uses the PHP image pinned in parity.toml.
//
// PHP is the oracle: nothing here translates behaviour, it only calls the package and the library and
// records what they answer, including a sample from Mobile Detect's MIT-licensed test corpus.

declare(strict_types=1);

use Detection\MobileDetect;
use Illuminate\Contracts\Console\Kernel;
use Illuminate\Foundation\Application;
use Illuminate\Support\Facades\Blade;
use Riverskies\Laravel\MobileDetect\MobileDetectServiceProvider;

require __DIR__ . '/vendor/autoload.php';

const SEED = 20261205;
const SOUP_COUNT = 464;

date_default_timezone_set('UTC');
setlocale(LC_ALL, 'C');

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

// The rules, in the order Mobile Detect tries them, under the keys `is()` uses.
$rules = array_merge(
    Mobile_Detect::getPhoneDevices(),
    Mobile_Detect::getTabletDevices(),
    Mobile_Detect::getOperatingSystems(),
    Mobile_Detect::getBrowsers(),
    Mobile_Detect::getUtilities(),
);
$hits = array_fill_keys(array_keys($rules), 0);
$witnesses = [];

$files = glob($casesDir . '/*.json') ?: [];
sort($files);
$groups = array_map(fn (string $file) => basename($file, '.json'), $files);
foreach ([...$groups, 'vendor-agents', 'negative-rules'] as $group) {
    $cases = in_array($group, $groups, true)
        ? json_decode((string) file_get_contents("$casesDir/$group.json"), true, flags: JSON_THROW_ON_ERROR)
        : [];
    $inputs = match ($group) {
        'soups' => soups(),
        'vendor-agents' => vendor_agents(),
        'negative-rules' => negative_rules(),
        default => $cases['cases'],
    };
    $out = [];
    foreach ($inputs as $case) {
        // Generated groups record their inputs alongside the oracle's output.
        $entry = in_array($group, ['soups', 'vendor-agents', 'negative-rules'], true)
            ? $case
            : ['id' => $case['id']];
        $entry['out'] = match ($group) {
            'user-agents', 'synthetic' => verdicts(detector($case), $case),
            'soups', 'vendor-agents' => verdicts(detector($case), $case),
            'negative-rules' => ['matches' => detector($case)->is($case['rule'])],
            'headers' => headers($case),
            'is' => is_calls($case),
            'library' => library(),
            'directives' => render($case, $cases['devices'][$case['device']] ?? null),
            'differences' => difference($case),
            default => throw new InvalidArgumentException("unknown group {$group}"),
        };
        $out[] = $entry;
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'pcre' => PCRE_VERSION,
            'locale' => 'C',
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];
    file_put_contents(
        "$outDir/$group.json",
        json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n",
    );
}

$unwitnessed = array_keys(array_filter($hits, fn (int $count) => $count === 0));
if ($unwitnessed !== []) {
    fwrite(STDERR, 'rules without a positive witness in user-agents, synthetic or soups: ' . implode(', ', $unwitnessed) . "\n");
    exit(1);
}

/** The detector a UA case or a headers case describes. */
function detector(array $case): MobileDetect
{
    if (isset($case['headers'])) {
        // With an explicit User-Agent, the two-argument constructor: the value wins over the headers'.
        return new MobileDetect(server_keys($case), $case['ua'] ?? null);
    }
    return new MobileDetect([], $case['ua']);
}

/** The headers of a case as a request gives them to PHP: `HTTP_` keys, uppercased, `-` as `_`. */
function server_keys(array $case): array
{
    $server = [];
    foreach ($case['headers'] as $name => $value) {
        $key = 'HTTP_' . strtoupper(str_replace('-', '_', $name));
        $server[$key] = header_value($value);
    }
    // Mobile Detect reads $_SERVER for an empty array, as it does in a request.
    foreach (array_keys($_SERVER) as $key) {
        if (str_starts_with($key, 'HTTP_')) {
            unset($_SERVER[$key]);
        }
    }
    return $server;
}

/**
 * A header value as a case writes it: text; `{"hex": "..."}` for bytes that are not text; or a list of
 * parts, where `[text, count]` is `text` repeated `count` times.
 */
function header_value(array|string $value): string
{
    if (is_string($value)) {
        return $value;
    }
    if (array_is_list($value)) {
        if (count($value) === 2 && is_string($value[0]) && is_int($value[1])) {
            return str_repeat($value[0], $value[1]);
        }
        return implode('', array_map(header_value(...), $value));
    }
    return pack('H*', $value['hex']);
}

/** `isMobile()`, `isTablet()`, and every rule that matches, in order. */
function verdicts(MobileDetect $detect, array $case): array
{
    global $rules, $hits, $witnesses;
    $matched = [];
    foreach ($rules as $name => $regex) {
        if ($detect->match($regex)) {
            $matched[] = $name;
            $hits[$name]++;
            $ua = $case['ua'] ?? '';
            if ($ua !== '' && (!isset($witnesses[$name]) || strlen($ua) < strlen($witnesses[$name]))) {
                $witnesses[$name] = $ua;
            }
        }
    }
    if (isset($case['rule']) && !in_array($case['rule'], $matched, true)) {
        throw new RuntimeException("case {$case['id']} does not witness the rule {$case['rule']}");
    }
    return ['mobile' => $detect->isMobile(), 'tablet' => $detect->isTablet(), 'rules' => $matched];
}

/** The header answers of the library, with the prepared User-Agent as hex bytes. */
function headers(array $case): array
{
    $detect = detector($case);
    $userAgent = $detect->getUserAgent();
    return [
        'mobile' => $detect->isMobile(),
        'tablet' => $detect->isTablet(),
        'check_http_headers_for_mobile' => $detect->checkHttpHeadersForMobile(),
        'user_agent_hex' => $userAgent === null ? null : bin2hex($userAgent),
    ];
}

/** `is($key)` for each key, in the order given. */
function is_calls(array $case): array
{
    $detect = new MobileDetect([], $case['ua']);
    $answers = [];
    foreach ($case['keys'] as $key) {
        $answers[$key] = $detect->is($key);
    }
    return ['is' => $answers];
}

/** What the library and the package's directive classes report about themselves. */
function library(): array
{
    $detect = new MobileDetect();
    $tags = [];
    foreach (['Desktop', 'Handheld', 'Tablet', 'NotTablet', 'Mobile', 'NotMobile', 'Android', 'iOS'] as $directive) {
        $class = "Riverskies\\Laravel\\MobileDetect\\Directives\\{$directive}BladeDirective";
        $tags[] = array_map(fn ($method) => (new $class($detect))->$method(), ['openingTag', 'alternatingTag', 'closingTag']);
    }
    return [
        'script_version' => Mobile_Detect::getScriptVersion(),
        'version' => Mobile_Detect::VERSION,
        'ua_http_headers' => array_values($detect->getUaHttpHeaders()),
        'mobile_headers' => $detect->getMobileHeaders(),
        'mobile_headers_order' => array_keys($detect->getMobileHeaders()),
        'directive_tags' => $tags,
    ];
}

/**
 * The HTML Laravel renders with the package's real provider, for a request with this User-Agent.
 *
 * A case with `php` is one template, rendered from a string. A case with `views` names its templates
 * as an application names its view files, and `page` is the one that is rendered: the others are
 * layouts and includes.
 */
function render(array $case, ?string $userAgent): array
{
    if (!isset($userAgent)) {
        throw new InvalidArgumentException("unknown device {$case['device']} in {$case['id']}");
    }
    laravel();
    foreach (array_keys($_SERVER) as $key) {
        if (str_starts_with($key, 'HTTP_')) {
            unset($_SERVER[$key]);
        }
    }
    if ($userAgent !== '') {
        $_SERVER['HTTP_USER_AGENT'] = $userAgent;
    }
    // One detector per render, as a request has. The facade keeps its resolved instance until it is cleared.
    app()->forgetInstance('mobile-detect');
    app()->singleton('mobile-detect', fn () => new MobileDetect());
    Illuminate\Support\Facades\Facade::clearResolvedInstance('mobile-detect');
    $data = $case['data'] ?? [];
    if (isset($case['views'])) {
        foreach ($case['views'] as $name => $template) {
            $path = view_path($name);
            if (!is_dir(dirname($path)) && !mkdir(dirname($path), 0700, true)) {
                throw new RuntimeException('could not create the views directory');
            }
            file_put_contents($path, $template);
        }
        return ['html' => view($case['page'], $data)->render()];
    }
    return ['html' => Blade::render($case['php'], $data)];
}

/** Where the application looks for a view: `layout` is `resources/views/layout.blade.php`. */
function view_path(string $name): string
{
    return laravel()->basePath() . '/resources/views/' . str_replace('.', '/', $name) . '.blade.php';
}

/**
 * PHP behaviour the port does not reproduce: calls on one fresh detector, in the order the case lists
 * them (`is` with a key, or the magic `isXxx()`), or a tag that carries an argument.
 */
function difference(array $case): array
{
    if (isset($case['template'])) {
        $case['php'] = $case['template'];
        return render($case, $case['ua']);
    }
    $detect = new MobileDetect([], $case['ua']);
    $answers = [];
    foreach ($case['calls'] as [$method, $key]) {
        $answers[] = $method === 'is' ? $detect->is($key) : $detect->{'is' . $key}();
    }
    return ['answers' => $answers];
}

/**
 * A booted Laravel application with the package registered, as `config/app.php` registers it. It lives
 * in a temporary directory, so nothing is written into the repository.
 */
function laravel(): Application
{
    static $app;
    if ($app instanceof Application) {
        return $app;
    }
    $work = sys_get_temp_dir() . '/oxblade-mobile-detect-' . bin2hex(random_bytes(6));
    foreach (['bootstrap/cache', 'storage/logs', 'storage/framework/views'] as $directory) {
        if (!mkdir("$work/$directory", 0700, true)) {
            throw new RuntimeException('could not create the application directory');
        }
    }
    register_shutdown_function(static function () use ($work): void {
        remove_directory($work);
    });
    $app = Application::configure(basePath: $work)->withExceptions(fn ($exceptions) => $exceptions)->create();
    $app->make(Kernel::class)->bootstrap();
    config(['app.debug' => false, 'view.compiled' => "$work/storage/framework/views"]);
    $app->register(MobileDetectServiceProvider::class);
    Illuminate\Foundation\AliasLoader::getInstance()->alias(
        'MobileDetect',
        Riverskies\Laravel\MobileDetect\Facades\MobileDetect::class,
    );
    return $app;
}

function remove_directory(string $directory): void
{
    foreach (scandir($directory) ?: [] as $entry) {
        if ($entry === '.' || $entry === '..') {
            continue;
        }
        $path = "$directory/$entry";
        if (is_dir($path)) {
            remove_directory($path);
        } else {
            unlink($path);
        }
    }
    rmdir($directory);
}

/**
 * Strings built from a fixed token list and a fixed seed, for the rules whose PCRE has a lookahead
 * and for word boundaries. They are inputs, so they are written into the fixture too.
 */
function soups(): array
{
    $tokens = [
        'X11', 'x11', 'X11;', 'xiaomi', 'XiaoMi', 'POCOPHONE F1', 'Redmi Note 9S', 'GOA', 'GoAnna', 'goanna', 'PadFone',
        'PadFone 2', 'Mobile', 'mobile', 'Tablet', 'Tablet PC', 'PC', 'Version', 'EdgiOS', 'Safari', 'MobileSafari',
        'Android', 'Android 4.4.3;', 'Silk/67.3.1 like Chrome/67.0.3396.87', 'Silk/2.8', 'Mozilla/5.0 (',
        'iPhone; CPU iPhone OS 17_5 like Mac OS X)', 'iPad', 'iPod', 'Windows NT 6.2; ARM;', 'ARMBJS', 'ARM;',
        'Amazon CloudFront', 'ARM', 'arm', 'Build/', 'like Mac OS X)', 'AppleWebKit/537.36 (KHTML, like Gecko)',
        'Mobile Safari/537.36', 'OPR/108.0.0.0', 'Nintendo', 'Nintendo 3DS', 'SM-V700', 'HbbTV', 'SonyDTV', 'Skyfire/4.1',
        'bolt', 'teashark', 'DiigoBrowser', 'Mercury/8.0', 'PaleMoon/28.0', 'HuaweiBrowser/13.0', 'HarmonyOS', 'MeeGo',
        'BREW', 'Vertu', 'Lumia 2520', 'KFOT', 'Kindle', 'Kobo Touch', 'Nexus 7', 'Nexus 9', 'Pixel C', 'Transformer',
        'PlayBook', 'xoom', 'HP Slate 7', 'BNTV400', 'A100', 'SM-T870', 'GT-P1000', 'K080', '97D', 'MID-WCDMA',
        'rk30sdk', 'LogicPD Zoom2', 'Googlebot', 'Googlebot-Mobile', 'facebookexternalhit', 'YandexBot', 'bingbot',
        'Twitterbot', 'DuckDuckBot', 'Baiduspider', 'IEMobile', 'BlackBerry', 'BlackBerryTablet', 'Nokia', 'NokiaN95',
        'SonyEricsson', 'PalmSource', 'webOS', 'Symbian', 'Series60', 'WAP', 'wml', 'pocket', 'PDA;', 'Smartphone',
        'Nexus One', 'HTC', 'Motorola', 'DROIDX', 'MOT-', 'SM-G950F', 'LG-P500', 'Asus', 'ONEPLUS', 'CPH2663', 'HMSCore',
        'Huawei', 'MediaPad', 'AdobeAir', 'Windows Phone 8.1', 'Windows CE', 'Presto', 'Gecko', 'like Gecko',
        'Safari/604.1', 'CriOS', 'FxiOS', 'EdgiOS/46.3.13', 'Coast/1.0', 'MicroMessenger', 'UCWEB', 'Obigo', 'NF-Browser',
        'Tapatalk', 'Playstation Vita', 'PlayStation 4', 'Xbox', 'SM-T595', 'Barnes & Noble', '; ', ' (', ') ', '/',
        ' ', '-', '_', 'Build', 'kai', 'wv', 'zh-cn', 'en-us', 'de-de', ' U; ', 'Linux; ', 'AppleWebKit/534.30',
    ];
    $counts = [1, 2, 2, 3, 3, 4, 5, 8, 12];
    $separators = ['', ' ', ' ', ' ', '; ', '/', ') ', '(', '-', '_', "\t"];
    mt_srand(SEED);
    $cases = [];
    for ($index = 0; $index < SOUP_COUNT; $index++) {
        $parts = [];
        for ($part = 0; $part < $counts[mt_rand(0, count($counts) - 1)]; $part++) {
            $token = $tokens[mt_rand(0, count($tokens) - 1)];
            if (mt_rand(0, 3) === 0) {
                $token = implode('', array_map(
                    fn (string $char) => mt_rand(0, 1) === 1 ? strtoupper($char) : strtolower($char),
                    mb_str_split($token),
                ));
            }
            $parts[] = $token;
        }
        $cases[] = ['id' => sprintf('soup-%03d', $index), 'ua' => implode($separators[mt_rand(0, count($separators) - 1)], $parts)];
    }
    return $cases;
}

/** Take up to three deterministic examples per vendor from Mobile Detect's own test corpus. */
function vendor_agents(): array
{
    $dir = __DIR__ . '/vendor/mobiledetect/mobiledetectlib/tests/providers/vendors';
    if (!is_dir($dir)) {
        return [];
    }
    // Read provider files in sorted order rather than requiring UA_List.inc.php,
    // which iterates the directory in filesystem order.
    $files = glob($dir . '/*.php') ?: [];
    sort($files, SORT_STRING);
    $vendors = [];
    foreach ($files as $file) {
        $listNew = include $file;
        if (is_array($listNew)) {
            $vendors = array_merge($vendors, $listNew);
        }
    }
    ksort($vendors, SORT_STRING);
    $cases = [];
    foreach ($vendors as $vendor => $agents) {
        $agents = array_filter(array_keys($agents), fn ($ua) => is_string($ua) && preg_match('//u', $ua));
        usort($agents, fn ($a, $b) => strcmp(hash('sha256', $a), hash('sha256', $b)));
        foreach (array_slice($agents, 0, 3) as $ua) {
            $cases[] = [
                'id' => 'vendor-' . substr(hash('sha256', $vendor . "\0" . $ua), 0, 16),
                'ua' => $ua,
            ];
        }
    }
    return $cases;
}

/** Find a mutation of each rule's shortest positive witness for which PHP answers false. */
function negative_rules(): array
{
    global $rules, $witnesses;
    $cases = [];
    foreach (array_keys($rules) as $rule) {
        $positive = mb_str_split($witnesses[$rule] ?? throw new RuntimeException("no positive witness for $rule"));
        $count = count($positive);
        for ($length = 1; $length <= $count; $length++) {
            for ($start = 0; $start + $length <= $count; $start++) {
                $ua = implode('', array_slice($positive, 0, $start)) . '!'
                    . implode('', array_slice($positive, $start + $length));
                if (!detector(['ua' => $ua])->is($rule)) {
                    $cases[] = ['id' => 'negative-' . strtolower($rule), 'rule' => $rule, 'ua' => $ua];
                    continue 3;
                }
            }
        }
        throw new RuntimeException("no negative witness for $rule");
    }
    return $cases;
}
