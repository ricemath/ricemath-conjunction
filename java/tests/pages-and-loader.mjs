import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import test from 'node:test';

const page = readFileSync('java/README.md', 'utf8');
const library = resolve('target/release/libricemath_conjunction_capi.so');
const classes = resolve('target/java/classes');
const main = 'com.ricemath.conjunction.BindingTest';

// Given the Maven build, when compiling the binding, then an explicit compiler supports release 22.
test('Maven pins a compiler that supports the Java release', () => {
  const pom = readFileSync('java/pom.xml', 'utf8');
  const compiler = pom.match(/<plugin>\s*<groupId>org\.apache\.maven\.plugins<\/groupId>\s*<artifactId>maven-compiler-plugin<\/artifactId>\s*<version>([^<]+)<\/version>/);
  assert.ok(compiler, 'pin maven-compiler-plugin rather than the Maven default');
  const [major, minor] = compiler[1].split('.').map(Number);
  assert.ok(major > 3 || (major === 3 && minor >= 6), 'compiler supports maven.compiler.release');
  assert.match(pom, /<maven\.compiler\.release>22<\/maven\.compiler\.release>/);
});

function run(command, args, options = {}) {
  const result = spawnSync(command, args, { encoding: 'utf8', timeout: 20000, ...options });
  assert.ifError(result.error);
  return result;
}

function probe(options = [], environment = {}, classpath = classes) {
  const env = { ...process.env, ...environment };
  delete env.JAVA_TOOL_OPTIONS;
  delete env.JDK_JAVA_OPTIONS;
  delete env._JAVA_OPTIONS;
  if (!Object.hasOwn(environment, 'RICEMATH_CONJUNCTION_LIB')) delete env.RICEMATH_CONJUNCTION_LIB;
  return run('java', ['--enable-native-access=ALL-UNNAMED', ...options, '-cp', classpath, main, 'probe'], { env });
}

// Given the user example, when compiled and run, then its output equals the page's output.
test('complete Java page example and error output', () => {
  const block = page.match(/```java\n(import [\s\S]*?)\n```[\s\S]*?```text\n([\s\S]*?)\n```/);
  assert.ok(block, 'complete example with output');
  const dir = resolve('target/java/page');
  mkdirSync(dir, { recursive: true });
  writeFileSync(`${dir}/Example.java`, block[1]);
  let result = run('javac', ['--release', '22', '-Xlint:all', '-Werror', '-cp', classes, '-d', dir, `${dir}/Example.java`]);
  assert.equal(result.status, 0, result.stderr);
  result = run('java', ['--enable-native-access=ALL-UNNAMED', `-Dricemath.conjunction.lib=${library}`,
    '-cp', `${classes}:${dir}`, 'Example']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.trim(), block[2].trim());
});

// Given both configured paths, when the loader starts, then the property wins.
test('property precedes the environment', () => {
  const result = probe([`-Dricemath.conjunction.lib=${library}`], { RICEMATH_CONJUNCTION_LIB: '/missing/library' });
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^\d+\.\d+\.\d+/);
});

// Given an environment path, when no property is set, then the loader uses that file.
test('environment library path', () => {
  const result = probe([], { RICEMATH_CONJUNCTION_LIB: library });
  assert.equal(result.status, 0, result.stderr);
});

// Given no configured file, when a native file is in the jar, then it is extracted and loaded.
test('jar resource precedes the system path', () => {
  const dir = resolve('target/java/packed');
  mkdirSync(`${dir}/native/linux-x86_64`, { recursive: true });
  mkdirSync(`${dir}/native/linux-aarch64`, { recursive: true });
  copyFileSync(library, `${dir}/native/linux-x86_64/libricemath_conjunction_capi.so`);
  copyFileSync(library, `${dir}/native/linux-aarch64/libricemath_conjunction_capi.so`);
  const jar = resolve('target/java/packed-test.jar');
  const packed = run('jar', ['--create', '--file', jar, '-C', classes, '.', '-C', dir, 'native']);
  assert.equal(packed.status, 0, packed.stderr);
  const result = probe(['-Djava.library.path=/missing/path'], {}, jar);
  assert.equal(result.status, 0, result.stderr);
});

// Given no property, environment or resource, when the system path has the file, then it loads.
test('system library path fallback', () => {
  const result = probe([`-Djava.library.path=${resolve('target/release')}`]);
  assert.equal(result.status, 0, result.stderr);
});

// Given an unavailable native file, when loading fails, then the diagnostic names the remedy and file.
test('failed loading names the property and file', () => {
  for (const options of [['-Dricemath.conjunction.lib=/missing/library'], ['-Djava.library.path=/missing/path']]) {
    const result = probe(options);
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /ricemath\.conjunction\.lib/);
    assert.match(result.stderr, /libricemath_conjunction_capi\.so/);
  }
});

// Given a jar with no folder for this platform, when the loader runs, then the error names the platform and the property.
test('missing platform names the platform and the property', () => {
  const jar = resolve('target/java/packed-test.jar');
  const result = probe(['-Dos.name=Plan9', '-Dos.arch=riscv64', '-Djava.library.path=/missing/path'], {}, jar);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /plan9-riscv64/);
  assert.match(result.stderr, /ricemath\.conjunction\.lib/);
});
