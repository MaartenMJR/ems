# jEEBus's Controllable System demo for LPC and LPP (Fraunhofer ISE, EPL-2.0),
# built from a pinned commit: the project publishes no image. Written for the
# classic builder, which is what testcontainers drives.
FROM eclipse-temurin:17-jdk@sha256:1d0ac6d98a063ae0e3971141faa815077dbf7a76aff7759fd1123d7256307ca9 AS build
RUN apt-get update -qq && apt-get install -qq -y --no-install-recommends git >/dev/null
# v1.1.0 (2026-09-09), by commit: a tag can be moved, a commit cannot.
RUN git clone -q https://github.com/openmuc/jeebus.usecase.powerlimitation.controllablesystem.git /src \
 && git -C /src -c advice.detachedHead=false checkout -q c9f635a5e1460bec737d6a24f7481192deb02081
WORKDIR /src
RUN ./gradlew --no-daemon --console=plain --warning-mode=none :demo:installDist

FROM eclipse-temurin:17-jre@sha256:7b3f930567d8ba7b2abb76dda6a57a4ee8d626e561358e59913dd10a86284acf
COPY --from=build /src/projects/demo/build/install/demo/lib /opt/demo/lib
# The demo opens its keystore through a file path, which a resource inside a
# jar does not have, so the resources directory comes first on the class path.
COPY --from=build /src/projects/demo/src/main/resources /opt/demo/resources
WORKDIR /opt/demo
ENTRYPOINT ["java", "-cp", "/opt/demo/resources:/opt/demo/lib/*", "org.openmuc.jeebus.usecase.powerlimitation.controllablesystem.demo.Main"]
