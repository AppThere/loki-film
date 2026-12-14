// CI only: the Gradle legs copy this into ~/.gradle/init.d before they build (see the setup-command of this
// repository's Compose workflow). Maven Central answers runners on shared cloud addresses with "429 Too Many
// Requests" when they download too much at once, and Gradle's few short retries give up after three seconds.
//
// 1. Google's mirror of Maven Central is asked first, in every build of the run (the app's and Loki Text's,
//    which it includes), so most downloads never reach repo.maven.apache.org. An artifact the mirror lacks
//    still comes from the repositories the settings list, Maven Central among them.
// 2. `ciFetchDependencies` downloads the external libraries the checks build with, so the workflow can keep
//    them in its cache before the checks start: a run that restores the cache asks no repository for them.

val mavenCentralMirror = "https://maven-central.storage-download.googleapis.com/maven2/"

gradle.beforeSettings {
    // Added before the settings script runs, so the mirror comes ahead of what it lists.
    pluginManagement.repositories.maven(mavenCentralMirror) { name = "MavenCentralMirror" }
    dependencyResolutionManagement.repositories.maven(mavenCentralMirror) { name = "MavenCentralMirror" }
}

// Configurations the checks never resolve: the iOS targets (not built on Linux), lint, release and instrumented
// Android tests. Leaving them out keeps the cache to what a run uses.
val notFetched = Regex("ios|lint|release|androidtest|testfixtures", RegexOption.IGNORE_CASE)

gradle.allprojects {
    val project = this
    tasks.register("ciFetchDependencies") {
        group = "ci"
        description = "Downloads the external libraries of this project's configurations, for the CI cache."
        notCompatibleWithConfigurationCache("Resolves the project's configurations while it runs.")
        val configurations = project.configurations
        doLast {
            configurations
                .filter { it.isCanBeResolved && !notFetched.containsMatchIn(it.name) }
                .forEach { configuration ->
                    try {
                        configuration.incoming.artifactView {
                            lenient(true)
                            componentFilter { it is org.gradle.api.artifacts.component.ModuleComponentIdentifier }
                        }.files.files
                    } catch (e: Exception) {
                        logger.lifecycle("ciFetchDependencies: skipped ${configuration.name}: ${e.message}")
                    }
                }
        }
    }
}
