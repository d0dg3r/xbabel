/*
 * Video engine hang on Radeon 780M (Phoenix), without any xbabel code: ticket 12.
 *
 * One key frame per size, one encoder after the other. A first VA display stays open; each
 * encoder has a display of its own. The kernel then logs "ring vcn_unified_0 timeout" and the
 * driver aborts the process.
 *
 *   gcc vcn-hang-repro.c -o vcn-hang-repro -lavcodec -lavutil
 *   ./vcn-hang-repro 1280x720 256x144 2560x1440 1280x720 480x270
 *   journalctl -k -g vcn_unified_0
 *
 * Random orders of five sizes hung in 10 of 16 runs. SHARED=1 (one display for all encoders)
 * hung in 4 of 262. Save open work first.
 */
#include <libavcodec/avcodec.h>
#include <libavutil/hwcontext.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static AVBufferRef *open_display(void) {
    AVBufferRef *display = NULL;
    av_hwdevice_ctx_create(&display, AV_HWDEVICE_TYPE_VAAPI, "/dev/dri/renderD128", NULL, 0);
    return display;
}

static int encode_one(AVBufferRef *display, int width, int height) {
    AVBufferRef *pool = av_hwframe_ctx_alloc(display);
    AVHWFramesContext *frames = (AVHWFramesContext *)pool->data;
    frames->format = AV_PIX_FMT_VAAPI;
    frames->sw_format = AV_PIX_FMT_NV12;
    frames->width = width;
    frames->height = height;
    frames->initial_pool_size = 16;
    av_hwframe_ctx_init(pool);

    AVCodecContext *encoder = avcodec_alloc_context3(avcodec_find_encoder_by_name("h264_vaapi"));
    encoder->width = width;
    encoder->height = height;
    encoder->time_base = (AVRational){1, 15};
    encoder->framerate = (AVRational){15, 1};
    encoder->pix_fmt = AV_PIX_FMT_VAAPI;
    encoder->bit_rate = 2000000;
    encoder->hw_frames_ctx = av_buffer_ref(pool);
    int result = avcodec_open2(encoder, NULL, NULL);

    AVFrame *gray = av_frame_alloc(), *surface = av_frame_alloc();
    AVPacket *packet = av_packet_alloc();
    if (result == 0) {
        gray->format = AV_PIX_FMT_NV12;
        gray->width = width;
        gray->height = height;
        av_frame_get_buffer(gray, 0);
        memset(gray->data[0], 90, gray->linesize[0] * height);
        memset(gray->data[1], 128, gray->linesize[1] * height / 2);
        av_hwframe_get_buffer(pool, surface, 0);
        av_hwframe_transfer_data(surface, gray, 0);
        avcodec_send_frame(encoder, surface);
        avcodec_send_frame(encoder, NULL);
        result = avcodec_receive_packet(encoder, packet);
    }
    av_packet_free(&packet);
    av_frame_free(&gray);
    av_frame_free(&surface);
    avcodec_free_context(&encoder);
    av_buffer_unref(&pool);
    return result;
}

int main(int count, char **sizes) {
    AVBufferRef *held = open_display();
    if (!held) return 1;
    for (int at = 1; at < count; at++) {
        int width = 0, height = 0;
        sscanf(sizes[at], "%dx%d", &width, &height);
        AVBufferRef *own = getenv("SHARED") ? av_buffer_ref(held) : open_display();
        printf("%s: %d\n", sizes[at], encode_one(own, width, height));
        fflush(stdout);
        av_buffer_unref(&own);
    }
    av_buffer_unref(&held);
    return 0;
}
