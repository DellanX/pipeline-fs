import { createSharedComposable, useIntervalFn } from '@vueuse/core';
import { computed, ref } from 'vue';
import type { Capabilities } from './types/Capabilities.js';
import type { HealthData } from './types/HealthData.js';
import type { ServiceStatus } from './types/ServiceStatus.js';
import { useFetch } from './useFetch.js';

function createHealthState() {
    const lastChecked = ref<Date | null>(null);
    const { data, error, execute, statusCode, isFetching } = useFetch(
        '/health',
        {
            immediate: false,
            refetch: false,
            updateDataOnError: true,
            async onFetchError({ response, error: fetchError }) {
                // Health endpoints commonly return a non-2xx status while
                // still including a JSON body that describes the degraded state.
                if (response && !response.ok) {
                    try {
                        const body = await response.clone().json();
                        if (body && typeof body === 'object' && typeof body.status === 'string') {
                            return { data: body, error: null };
                        }
                    } catch {
                        // The response body was not JSON; keep the original error.
                    }
                }
                return { data: null, error: fetchError };
            },
        },
    ).json<HealthData>();

    const connected = computed(
        () =>
            !error.value &&
            data.value !== null &&
            // Keep the last known state visible while a re-check is in flight.
            (statusCode.value !== null || isFetching.value),
    );
    const healthStatus = computed(() =>
        typeof data.value?.status === 'string' ? data.value.status.trim().toLowerCase() : null,
    );
    const isHealthy = computed(() => connected.value && healthStatus.value === 'healthy');
    const isDegraded = computed(() => connected.value && healthStatus.value === 'degraded');
    const isUnhealthy = computed(
        () => connected.value && !isHealthy.value && !isDegraded.value,
    );
    const capabilities = computed<Capabilities | null>(() =>
        connected.value ? data.value?.capabilities ?? null : null,
    );
    const status = computed<ServiceStatus>(() => ({
        connected: connected.value,
        isHealthy: isHealthy.value,
        isDegraded: isDegraded.value,
        isUnhealthy: isUnhealthy.value,
        lastChecked: lastChecked.value,
        healthData: connected.value ? data.value ?? null : null,
        capabilities: capabilities.value,
    }));

    let inFlight: Promise<void> | null = null;
    const refreshStatus = () => {
        if (inFlight) return inFlight;

        inFlight = (async () => {
            try {
                await execute();
            } finally {
                lastChecked.value = new Date();
                inFlight = null;
            }
        })();
        return inFlight;
    };

    const canQuery = (capability: keyof Capabilities) =>
        isHealthy.value && capabilities.value?.[capability] === true;

    useIntervalFn(() => void refreshStatus(), 30_000);
    void refreshStatus();

    return {
        status,
        connected,
        isHealthy,
        isDegraded,
        isUnhealthy,
        isChecking: isFetching,
        capabilities,
        refreshStatus,
        canQuery,
    };
}

export const useHealth = createSharedComposable(createHealthState);
export default useHealth;