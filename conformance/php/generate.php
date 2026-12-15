<?php

// Runs every case in ../cases/*.json through cocur/slugify v4.8.0 and writes
// ../fixtures/<group>.json plus ../fixtures/manifest.json with provenance.

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Cocur\Slugify\Bridge\Laravel\SlugifyFacade;
use Cocur\Slugify\Bridge\Laravel\SlugifyServiceProvider;
use Cocur\Slugify\RuleProvider\DefaultRuleProvider;
use Cocur\Slugify\RuleProvider\FileRuleProvider;
use Cocur\Slugify\Slugify;
use Illuminate\Container\Container;
use Illuminate\Support\Facades\Facade;

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode(
    (string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'),
    true,
    flags: JSON_THROW_ON_ERROR,
);
$trackedPackages = [
    'cocur/slugify',
    'illuminate/container',
    'illuminate/support',
];
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    if (in_array($package['name'], $trackedPackages, true)) {
        $versions[$package['name']] = $package['version'];
    }
}
ksort($versions);

$files = glob($casesDir . '/*.json') ?: [];
sort($files);

$manifestFiles = [];
$totalCases = 0;

foreach ($files as $file) {
    $group = basename($file, '.json');
    $decoded = json_decode(
        (string) file_get_contents($file),
        true,
        flags: JSON_THROW_ON_ERROR,
    );
    $out = [];
    foreach ($decoded['cases'] as $case) {
        $out[] = [
            'id' => $case['id'],
            'in' => $case,
            'out' => dispatch($case),
        ];
    }

    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];

    file_put_contents(
        "$outDir/$group.json",
        json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n",
    );
    $manifestFiles["$group.json"] = count($out);
    $totalCases += count($out);
}

ksort($manifestFiles);
$manifest = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => $versions,
    'files' => $manifestFiles,
    'total_cases' => $totalCases,
];
file_put_contents(
    "$outDir/manifest.json",
    json_encode($manifest, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n",
);

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function dispatch(array $case): array
{
    return match ($case['fn']) {
        'slugify' => runSlugify($case),
        'unknown_ruleset' => runUnknownRuleset($case),
        'file_provider' => runFileProvider($case),
        'default_provider_meta' => runDefaultProviderMeta($case),
        'laravel' => runLaravel($case),
        default => throw new InvalidArgumentException("unknown fn {$case['fn']}"),
    };
}

/**
 * @param array<string, mixed> $case
 */
function resolveInput(array $case): string
{
    $text = (string) ($case['input'] ?? '');
    if (isset($case['input_repeat'])) {
        return str_repeat($text, (int) $case['input_repeat']);
    }
    return $text;
}

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function runSlugify(array $case): array
{
    $ctorOptions = $case['constructor_options'] ?? [];
    $slugify = !empty($case['use_create'])
        ? Slugify::create($ctorOptions)
        : new Slugify($ctorOptions);

    foreach ($case['activate_rulesets'] ?? [] as $ruleset) {
        $slugify->activateRuleSet((string) $ruleset);
    }

    foreach ($case['add_rule'] ?? [] as $pair) {
        $slugify->addRule((string) $pair[0], (string) $pair[1]);
    }

    if (isset($case['add_rules'])) {
        $slugify->addRules($case['add_rules']);
    }

    $callOptions = $case['call_options'] ?? null;
    $slug = $slugify->slugify(resolveInput($case), $callOptions);

    if (!empty($case['hash_output'])) {
        $result = [
            'slug_sha256' => hash('sha256', $slug),
            'slug_len' => strlen($slug),
            'slug_prefix' => substr($slug, 0, 64),
            'slug_suffix' => substr($slug, -64),
        ];
    } else {
        $result = ['slug' => $slug];
    }

    if (isset($case['follow_up'])) {
        $fu = $case['follow_up'];
        $result['follow_up_slug'] = $slugify->slugify(
            (string) $fu['input'],
            $fu['call_options'] ?? null,
        );
    }

    return $result;
}

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function runUnknownRuleset(array $case): array
{
    $mode = (string) $case['mode'];
    $ruleset = (string) $case['ruleset'];

    try {
        match ($mode) {
            'construct' => new Slugify(['rulesets' => [$ruleset]]),
            'activate' => (new Slugify())->activateRuleSet($ruleset),
            'per_call' => (new Slugify())->slugify('hello', ['ruleset' => $ruleset]),
            'provider' => (new DefaultRuleProvider())->getRules($ruleset),
            default => throw new InvalidArgumentException("unknown mode $mode"),
        };
    } catch (OutOfBoundsException $e) {
        return [
            'error' => 'OutOfBoundsException',
            'message' => $e->getMessage(),
        ];
    }

    throw new RuntimeException("expected OutOfBoundsException for mode=$mode ruleset=$ruleset");
}

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function runFileProvider(array $case): array
{
    $tmpDir = sys_get_temp_dir() . '/slugify-conformance-' . hash('sha256', (string) $case['id']);
    @mkdir($tmpDir, 0o755, true);

    $written = [];
    try {
        foreach ($case['files'] as $name => $rules) {
            $path = $tmpDir . DIRECTORY_SEPARATOR . $name . '.json';
            file_put_contents($path, json_encode($rules, JSON_UNESCAPED_UNICODE));
            $written[] = $path;
        }

        $provider = new FileRuleProvider($tmpDir);
        $ctorOptions = $case['constructor_options'] ?? ['rulesets' => []];
        $slugify = new Slugify($ctorOptions, $provider);

        foreach ($case['activate_rulesets'] ?? [] as $ruleset) {
            $slugify->activateRuleSet((string) $ruleset);
        }

        $slug = $slugify->slugify(
            (string) $case['input'],
            $case['call_options'] ?? null,
        );

        return ['slug' => $slug];
    } finally {
        foreach ($written as $path) {
            @unlink($path);
        }
        @rmdir($tmpDir);
    }
}

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function runDefaultProviderMeta(array $case): array
{
    $provider = new DefaultRuleProvider();
    $ref = new ReflectionProperty($provider, 'rules');
    /** @var array<string, array<string, string>> $all */
    $all = $ref->getValue($provider);
    ksort($all);

    $counts = [];
    foreach ($all as $name => $rules) {
        $counts[$name] = count($rules);
    }

    return [
        'const_lowercase_numbers_dashes' => Slugify::LOWERCASE_NUMBERS_DASHES,
        'ruleset_count' => count($counts),
        'rulesets' => $counts,
    ];
}

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function runLaravel(array $case): array
{
    $app = new Container();
    Facade::clearResolvedInstances();
    Facade::setFacadeApplication($app);

    $provider = new SlugifyServiceProvider($app);
    $provider->register();

    $action = (string) $case['action'];
    if ($action === 'provides') {
        return ['provides' => $provider->provides()];
    }

    if ($action === 'singleton') {
        $first = $app->make('slugify');
        $second = $app->make('slugify');
        return [
            'same_instance' => $first === $second,
            'slug' => $first->slugify((string) $case['input']),
        ];
    }

    if ($action === 'facade') {
        $slug = SlugifyFacade::slugify(
            (string) $case['input'],
            $case['call_options'] ?? null,
        );
        $out = ['slug' => $slug];
        if (isset($case['follow_up'])) {
            $fu = $case['follow_up'];
            $out['follow_up_slug'] = SlugifyFacade::slugify(
                (string) $fu['input'],
                $fu['call_options'] ?? null,
            );
        }
        return $out;
    }

    throw new InvalidArgumentException("unknown laravel action $action");
}
