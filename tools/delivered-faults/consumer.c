#if defined(__APPLE__)
#define _DARWIN_C_SOURCE
#else
#define _GNU_SOURCE
#endif
#include "weekend_db.h"
#include <assert.h>
#if !defined(_WIN32)
#include <dlfcn.h>
#include <sys/resource.h>
#if defined(__APPLE__)
#include <sys/mount.h>
#include <sys/stat.h>
#endif
#include <unistd.h>
#endif
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#if defined(__linux__)
#define LAST_MODE 5
#elif defined(__APPLE__)
#define LAST_MODE 5
#elif defined(_WIN32)
#define LAST_MODE 6
#else
#error unsupported delivered fault fixture host
#endif
#ifdef NDEBUG
#error assertions required
#endif
#define OK(call) assert((call)==WDB_OK)
static void (*arm)(const char*,int);
static void (*disarm)(void);
static int (*fault_count)(int);
static wdb_value *bytes(wdb_database *db,unsigned char byte,size_t length) {
    uint8_t buffer[65536];assert(length<=sizeof buffer);memset(buffer,byte,length);
    wdb_value *value=NULL;OK(wdb_value_make(db,WDB_BYTES,0,buffer,length,&value));return value;
}
static void put(wdb_tx *tx,const char *key,wdb_value *value) {
    OK(wdb_tx_put(tx,1,(const uint8_t*)key,strlen(key),value));
}
static void verify_bytes(wdb_value *value,int byte,size_t length) {
    uint8_t buffer[65536];size_t required=0;
    OK(wdb_value_bytes(value,buffer,sizeof buffer,&required));assert(required==length);
    for(size_t i=0;i<length;++i)assert(buffer[i]==byte);
}
static void blob(wdb_snapshot *view,const char *key,int byte,size_t length) {
    wdb_value *value=NULL;OK(wdb_snapshot_get(view,1,(const uint8_t*)key,strlen(key),&value));
    verify_bytes(value,byte,length);
    OK(wdb_value_release(value));
}
/* Set only in the actual APFS exhaustion processes. A 96 KiB append can
 * fit in space reclaimed after the controller sees its first ENOSPC. */
static int apfs_exhaustion;
enum { PAYLOAD_CHUNKS = 128, CHUNK_BYTES = 65536 };
static wdb_value *payload_value(wdb_database *db) {
    if(!apfs_exhaustion)return bytes(db,0xa5,CHUNK_BYTES);
    wdb_value *list=NULL;
    OK(wdb_value_make(db,WDB_LIST,0,NULL,0,&list));
    for(int i=0;i<PAYLOAD_CHUNKS;++i) {
        wdb_value *chunk=bytes(db,(unsigned char)i,CHUNK_BYTES),*next=NULL;
        OK(wdb_list_push(list,chunk,&next));
        OK(wdb_value_release(chunk));OK(wdb_value_release(list));list=next;
    }
    return list;
}
static void verify_payload(wdb_snapshot *view) {
    if(!apfs_exhaustion) {blob(view,"payload",0xa5,CHUNK_BYTES);return;}
    wdb_value *list=NULL;
    OK(wdb_snapshot_get(view,1,(const uint8_t*)"payload",7,&list));
    size_t count=0;OK(wdb_value_len(list,&count));assert(count==PAYLOAD_CHUNKS);
    for(size_t i=0;i<count;++i) {
        wdb_value *chunk=NULL;OK(wdb_list_get(list,i,&chunk));
        verify_bytes(chunk,(int)i,CHUNK_BYTES);OK(wdb_value_release(chunk));
    }
    OK(wdb_value_release(list));
}
static void verify_view(wdb_snapshot *view,uint64_t revision,int candidate) {
    uint64_t actual;OK(wdb_snapshot_revision(view,&actual));assert(actual==revision);
    wdb_scan *rows=NULL;size_t n;OK(wdb_snapshot_scan(view,1,&rows));
    OK(wdb_scan_len(rows,&n));assert(n==(candidate?3u:1u));
    const char *keys_new[]={"payload","request","row"};
    for(size_t i=0;i<n;++i) {
        uint8_t key[32];size_t size=99;OK(wdb_scan_key(rows,i,key,sizeof key,&size));
        const char *expected=candidate?keys_new[i]:"row";
        assert(size==strlen(expected) && !memcmp(key,expected,size));
    }
    OK(wdb_scan_release(rows));blob(view,"row",candidate?2:1,32768);
    wdb_value *marker=NULL;
    int status=wdb_snapshot_get(view,1,(const uint8_t*)"request",7,&marker);
    if(candidate) {
        uint64_t request;assert(status==WDB_OK && marker);
        OK(wdb_value_scalar(marker,&request));assert(request==42);
        OK(wdb_value_release(marker));verify_payload(view);
    } else assert(status==WDB_NOT_FOUND && marker==NULL);
}
static void verify(wdb_database *db,uint64_t revision,int candidate) {
    wdb_snapshot *current=NULL,*old=NULL;OK(wdb_snapshot_acquire(db,&current));
    verify_view(current,revision,candidate);OK(wdb_snapshot_release(current));
    uint64_t ids[2];size_t n=99;OK(wdb_retained_ids(db,ids,2,&n));assert(n==1 && ids[0]==1);
    OK(wdb_retained_open(db,1,&old));verify_view(old,2,0);OK(wdb_snapshot_release(old));
}
static void candidate(wdb_database *db,wdb_tx **tx) {
    OK(wdb_tx_begin(db,WDB_RECORDS,tx));
    wdb_value *row=bytes(db,2,32768),*payload=payload_value(db),*request=NULL;
    OK(wdb_value_make(db,WDB_UNSIGNED,42,NULL,0,&request));
    put(*tx,"row",row);put(*tx,"payload",payload);put(*tx,"request",request);
    OK(wdb_value_release(row));OK(wdb_value_release(payload));OK(wdb_value_release(request));
}
static wdb_database *seed_database(const char *path) {
    wdb_database *db=NULL;OK(wdb_file_create((const uint8_t*)path,strlen(path),&db));
    uint64_t collection=0,revision=99,id=0;OK(wdb_collection_create(db,&collection));assert(collection==1);
    wdb_tx *tx=NULL;OK(wdb_tx_begin(db,WDB_RECORDS,&tx));wdb_value *one=bytes(db,1,32768);
    put(tx,"row",one);OK(wdb_value_release(one));OK(wdb_tx_commit(tx,&revision));assert(revision==2);OK(wdb_tx_release(tx));
    wdb_snapshot *old=NULL;OK(wdb_snapshot_acquire(db,&old));OK(wdb_snapshot_retain(db,old,&id));assert(id==1);
    OK(wdb_snapshot_release(old));verify(db,3,0);
    return db;
}
#if defined(__linux__)
static void (*fill_tmpfs)(const char*);
#elif defined(__APPLE__)
/* APFS can reclaim space while the consumer starts and builds its transaction.
 * Only extend the controller's existing ballast on its bounded test volume. */
static void refill_apfs(const char *directory,const char *database) {
    char path[1024];
    int n=snprintf(path,sizeof path,"%s/ballast",directory);
    assert(n>0 && (size_t)n<sizeof path);
    int fd=open(path,O_WRONLY|O_APPEND|O_NOFOLLOW);
    assert(fd>=0);
    struct stat file,db;
    struct statfs volume;
    assert(fstat(fd,&file)==0 && stat(database,&db)==0 && fstatfs(fd,&volume)==0);
    assert(S_ISREG(file.st_mode) && file.st_nlink==1 && file.st_dev==db.st_dev && file.st_ino!=db.st_ino);
    const off_t limit=256*1024*1024;
    assert(!strcmp(volume.f_fstypename,"apfs") && volume.f_bsize==4096);
    assert(volume.f_blocks<=(uint64_t)limit/4096 && file.st_size>0);
    unsigned char block[4096];
    memset(block,0x5a,sizeof block);
    off_t end=file.st_size;
    for(;;) {
        assert(end<=limit-(off_t)sizeof block);
        ssize_t written=write(fd,block,sizeof block);
        if(written<0) {assert(errno==ENOSPC);break;}
        assert(written>0);
        end+=written;
    }
    assert(close(fd)==0);
    fprintf(stderr,"APFS precommit refill=%lld errno=%d\n",(long long)(end-file.st_size),ENOSPC);
}
#endif
int main(int argc,char **argv) {
#if !defined(_WIN32)
    const struct rlimit no_core = {0, 0};
    assert(setrlimit(RLIMIT_CORE, &no_core) == 0);
#endif
    assert(argc==4 || argc==5);int recovering=argc==5;
    int verify_only=recovering && !strcmp(argv[1],"full");
    if(recovering)assert(verify_only || !strcmp(argv[1],"recover"));
    int seed_only=0;
#if defined(__APPLE__)
    seed_only=!recovering && !strcmp(argv[1],"seed");
#endif
    int mode=seed_only?5:atoi(recovering?argv[4]:argv[1]);assert(mode>=0 && mode<=LAST_MODE);
#if defined(__APPLE__)
    apfs_exhaustion=(mode==5);
#endif
#if defined(__APPLE__) || defined(__linux__)
    assert(!verify_only || mode==5);
#else
    assert(!verify_only || mode==6);
#endif
    if(!recovering && !seed_only) {
#if defined(_WIN32)
        arm=windows_arm;
        disarm=windows_disarm;
        fault_count=windows_count;
#else
        arm=(void(*)(const char*,int))dlsym(RTLD_DEFAULT,"qualification_arm");
        disarm=(void(*)(void))dlsym(RTLD_DEFAULT,"qualification_disarm");
        fault_count=(int(*)(int))dlsym(RTLD_DEFAULT,"qualification_count");assert(arm && disarm && fault_count);
#endif
    }
    uint8_t source[64];size_t need=99;OK(wdb_source_id(source,sizeof source,&need));
    assert(need==strlen(argv[3]) && !memcmp(source,argv[3],need));
    assert(wdb_abi_version()==1 && wdb_format_version()==2 && wdb_features()==3);
    char path[1024];assert(strlen(argv[2])<900);
    assert(snprintf(path,sizeof path,"%s/database.wdb",argv[2])>0);
    if(seed_only) {
        OK(wdb_close(seed_database(path)));
        printf("{\"mode\":5,\"seeded\":3,\"retained_revision\":2,\"verified\":true}\n");
        return 0;
    }
    if(recovering) {
        /* A fresh, uninstrumented process reconciles the marker before retry. */
        wdb_database *reopened=NULL;wdb_tx *retry=NULL;uint64_t revision=99;
        OK(wdb_file_open((const uint8_t*)path,strlen(path),&reopened));
        int published=mode==0 || mode==2 || mode==3;
        verify(reopened,published?4:3,published);
        if(verify_only) {
            OK(wdb_close(reopened));
            printf("{\"mode\":%d,\"reopened\":3,\"retained_revision\":2,\"verified\":true}\n",mode);
            return 0;
        }
        if(!published) {
            candidate(reopened,&retry);OK(wdb_tx_commit(retry,&revision));
            assert(revision==4);OK(wdb_tx_release(retry));
        }
        verify(reopened,4,1);OK(wdb_close(reopened));
        OK(wdb_file_open((const uint8_t*)path,strlen(path),&reopened));
        verify(reopened,4,1);OK(wdb_close(reopened));
        printf("{\"mode\":%d,\"reopened\":%d,\"final\":4,\"retained_revision\":2,\"verified\":true}\n",mode,published?4:3);
        return 0;
    }
    wdb_database *db=NULL;
#if defined(__APPLE__)
    if(mode==5) {
        OK(wdb_file_open((const uint8_t*)path,strlen(path),&db));
        verify(db,3,0);
    } else
#endif
    db=seed_database(path);
    uint64_t revision;
    wdb_tx *tx=NULL;
#if defined(__linux__)
    if(mode==5) {
        fill_tmpfs=(void(*)(const char*))dlsym(RTLD_DEFAULT,"qualification_fill_tmpfs");assert(fill_tmpfs);
        fill_tmpfs(argv[2]);
    }
#endif
    candidate(db,&tx);
#if defined(__APPLE__)
    if(apfs_exhaustion)refill_apfs(argv[2],path);
#endif
#if defined(_WIN32)
    arm(path,mode);
#else
    arm(path,mode==5?0:mode);
#endif
    /* A different inode must not consume this database's armed sync failure. */
    char other[1024];assert(snprintf(other,sizeof other,"%s/unrelated",argv[2])>0);
#if defined(_WIN32)
    windows_probe_unrelated(other);
    if(mode==6)windows_fill(argv[2]);
#else
    if(mode!=5) {int fd=open(other,O_WRONLY|O_CREAT|O_EXCL,0600);assert(fd>=0);assert(fsync(fd)==0);assert(close(fd)==0);}
#endif
    assert(fault_count(1)==0 && fault_count(0)==0);
    revision=UINT64_C(0xdeadbeefcafebabe);int status=wdb_tx_commit(tx,&revision);
    int expected=mode==0?WDB_OK:(mode==1 || mode>=5?WDB_IO:WDB_OUTCOME_UNKNOWN);
    if(status!=expected || revision!=(mode==0?4u:0u))
        fprintf(stderr,"commit mode=%d status=%d expected=%d revision=%llu writes=%d syncs=%d roots=%d witnesses=%d native_error=%d\n",
                mode,status,expected,(unsigned long long)revision,fault_count(4),fault_count(1),fault_count(2),fault_count(3),fault_count(5));
    assert(status==expected && revision==(mode==0?4u:0u));
    int hits=fault_count(0),syncs=fault_count(1),roots=fault_count(2),witnesses=fault_count(3),native_error=fault_count(5);
#if defined(_WIN32)
    assert(hits==(mode>0 && mode<6));
    assert(native_error==(mode==0?0:(mode>=5?ERROR_DISK_FULL:ERROR_IO_DEVICE)));
#else
    assert(hits==((mode>=1 && mode<=4)?1:0));
#endif
    assert(fault_count(4)>0);
    if(mode==0)assert(syncs==3 && roots==1 && witnesses==1);
    if(mode>=1 && mode<=3)assert(syncs==mode && roots==(mode>=2) && witnesses==(mode>=3));
    if(mode==4)assert(syncs==1 && roots==1 && witnesses==0);
    if(mode>=5)assert(syncs==0 && roots==0 && witnesses==0);
#if defined(__linux__) || defined(__APPLE__)
    if(mode==5)assert(native_error==ENOSPC);
#endif
    verify(db,mode==0?4:3,mode==0);
    revision=99;assert(wdb_tx_commit(tx,&revision)==WDB_CLOSED && revision==0);OK(wdb_tx_release(tx));
    if(mode!=0) {
        OK(wdb_tx_begin(db,WDB_RECORDS,&tx));revision=99;
        assert(wdb_tx_commit(tx,&revision)==WDB_RECOVERY_REQUIRED && revision==0);
        revision=99;assert(wdb_tx_commit(tx,&revision)==WDB_CLOSED && revision==0);OK(wdb_tx_release(tx));
    }
    disarm();OK(wdb_close(db));
    printf("{\"mode\":%d,\"status\":%d,\"visible\":%d,\"hits\":%d,\"syncs\":%d,\"root_writes\":%d,\"witness_writes\":%d,\"native_errno\":%d,\"verified\":true}\n",mode,status,mode==0?4:3,hits,syncs,roots,witnesses,native_error);
    return 0;
}
