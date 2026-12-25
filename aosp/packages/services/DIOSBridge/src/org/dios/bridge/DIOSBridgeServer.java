package org.dios.bridge;

import android.net.LocalServerSocket;
import android.net.LocalSocket;
import android.util.Log;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.List;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;

/**
 * Multi-client Unix-domain-socket server ({@code LocalServerSocket("dios_bridge_v1")})
 * pushing {@code BridgeEvent} frames to {@code DIOSShell} and dispatching inbound
 * {@code BridgeCommand} frames.
 */
public final class DIOSBridgeServer {
    private static final String TAG = "DIOSBridgeServer";

    public interface Listener {
        void onClientConnected(ClientSession session);
        void onCommandReceived(DIOSBridgeProtocol.ParsedCommand command, ClientSession session);
    }

    public static final class ClientSession {
        private final LocalSocket socket;
        private final OutputStream out;
        private final Object writeLock = new Object();

        ClientSession(LocalSocket socket) throws IOException {
            this.socket = socket;
            this.out = socket.getOutputStream();
        }

        public boolean sendFrame(byte[] frame) {
            synchronized (writeLock) {
                try {
                    out.write(frame);
                    out.flush();
                    return true;
                } catch (IOException e) {
                    close();
                    return false;
                }
            }
        }

        public void close() {
            try {
                socket.close();
            } catch (IOException ignored) {
            }
        }
    }

    private final Listener listener;
    private final List<ClientSession> clients = new CopyOnWriteArrayList<>();
    private final AtomicBoolean running = new AtomicBoolean(false);
    private final ExecutorService clientPool = Executors.newCachedThreadPool();
    private LocalServerSocket serverSocket;
    private Thread acceptThread;

    public DIOSBridgeServer(Listener listener) {
        this.listener = listener;
    }

    public void start() {
        if (!running.compareAndSet(false, true)) {
            return;
        }
        acceptThread = new Thread(this::acceptLoop, "dios-bridge-accept");
        acceptThread.setDaemon(true);
        acceptThread.start();
    }

    public void stop() {
        if (!running.compareAndSet(true, false)) {
            return;
        }
        if (serverSocket != null) {
            try {
                serverSocket.close();
            } catch (IOException ignored) {
            }
        }
        for (ClientSession c : clients) {
            c.close();
        }
        clients.clear();
        clientPool.shutdownNow();
    }

    public void broadcastJson(String json) {
        if (clients.isEmpty()) {
            return;
        }
        try {
            byte[] frame = DIOSBridgeProtocol.encodeFrame(json);
            for (ClientSession session : clients) {
                if (!session.sendFrame(frame)) {
                    clients.remove(session);
                }
            }
        } catch (IOException e) {
            Log.w(TAG, "Failed to encode broadcast frame", e);
        }
    }

    private void acceptLoop() {
        try {
            serverSocket = new LocalServerSocket(DIOSBridgeProtocol.SOCKET_NAME);
            Log.i(TAG, "Listening on abstract socket @" + DIOSBridgeProtocol.SOCKET_NAME);
            while (running.get()) {
                LocalSocket sock = serverSocket.accept();
                if (!running.get()) {
                    sock.close();
                    break;
                }
                ClientSession session = new ClientSession(sock);
                clients.add(session);
                Log.i(TAG, "Client connected to @" + DIOSBridgeProtocol.SOCKET_NAME + " (clients=" + clients.size() + ")");
                listener.onClientConnected(session);
                clientPool.execute(() -> readLoop(sock, session));
            }
        } catch (IOException e) {
            if (running.get()) {
                Log.e(TAG, "LocalServerSocket accept loop terminated", e);
            }
        }
    }

    private void readLoop(LocalSocket sock, ClientSession session) {
        try (InputStream in = sock.getInputStream()) {
            while (running.get()) {
                String json = DIOSBridgeProtocol.readFrame(in);
                if (json == null) {
                    break;
                }
                try {
                    DIOSBridgeProtocol.ParsedCommand cmd = DIOSBridgeProtocol.parseCommand(json);
                    listener.onCommandReceived(cmd, session);
                } catch (IOException parseErr) {
                    Log.w(TAG, "Ignoring malformed BridgeCommand: " + parseErr.getMessage());
                }
            }
        } catch (IOException ignored) {
        } finally {
            clients.remove(session);
            session.close();
        }
    }
}
