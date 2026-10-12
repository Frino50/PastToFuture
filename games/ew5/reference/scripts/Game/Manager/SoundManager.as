package Game.Manager
{
   public class SoundManager
   {
      
      private var datMgr:*;
      
      private var sndBgm:* = null;
      
      public function SoundManager(param1:*)
      {
         super();
         this.datMgr = param1;
      }
      
      public function setBgmVolume(param1:int) : *
      {
         this.datMgr.bgm_volume = param1;
         var _loc2_:Number = 0;
         if(this.datMgr.bgm_volume <= 0)
         {
            _loc2_ = 0;
         }
         else if(this.datMgr.bgm_volume == 1)
         {
            _loc2_ = 0.25;
         }
         else if(this.datMgr.bgm_volume == 2)
         {
            _loc2_ = 0.5;
         }
         else if(this.datMgr.bgm_volume >= 3)
         {
            _loc2_ = 1;
         }
         if(this.sndBgm)
         {
            this.sndBgm.setVolume(_loc2_);
         }
      }
      
      public function setSeVolume(param1:int) : *
      {
         this.datMgr.se_volume = param1;
      }
      
      public function playBgmCover() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_cover();
         this.sndBgm.playSoundLoop();
         this.setBgmVolume(this.datMgr.bgm_volume);
      }
      
      public function playBgmWorld() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_worldmap();
         this.sndBgm.playSoundLoop();
         this.setBgmVolume(this.datMgr.bgm_volume);
      }
      
      public function playBgmHeroTheme1() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_hero_theme_1();
         this.sndBgm.playSoundLoop();
         this.setBgmVolume(this.datMgr.bgm_volume);
      }
      
      public function playBgmHeroTheme2() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_hero_theme_2();
         this.sndBgm.playSoundLoop();
         this.setBgmVolume(this.datMgr.bgm_volume);
      }
      
      public function playBgmHeroTheme3() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_hero_theme_3();
         this.sndBgm.playSoundLoop();
         this.setBgmVolume(this.datMgr.bgm_volume);
      }
      
      public function playBgmWin() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_win();
         this.sndBgm.playSound();
         this.setBgmVolume(this.datMgr.bgm_volume);
      }
      
      public function playBgmLose() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_lose();
         this.sndBgm.playSound();
         this.sndBgm.setVolume(this.datMgr.bgm_volume);
      }
      
      public function playBgmBattle() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_battle();
         this.sndBgm.playSoundLoop();
         this.sndBgm.setVolume(this.datMgr.bgm_volume);
      }
      
      public function playBgmBattle2() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_battle_boss();
         this.sndBgm.playSoundLoop();
         this.sndBgm.setVolume(this.datMgr.bgm_volume);
      }
      
      public function playBgmBattle3() : *
      {
         if(this.sndBgm)
         {
            this.sndBgm.stopSound();
         }
         this.sndBgm = new bgm_battle_heroic();
         this.sndBgm.playSoundLoop();
         this.sndBgm.setVolume(this.datMgr.bgm_volume);
      }
      
      public function playSoundEffect(param1:String = "", param2:Number = 1) : *
      {
         var _loc5_:Number = NaN;
         var _loc3_:* = null;
         var _loc4_:Number = Math.random();
         switch(param1)
         {
            case "se_clang":
               _loc3_ = new se_clang();
               break;
            case "se_clang2":
               _loc3_ = new se_clang2();
               break;
            case "se_shoot":
               _loc3_ = new se_shoot();
               break;
            case "se_shoot2":
               _loc3_ = new se_shoot2();
               break;
            case "se_shootgun":
               _loc3_ = new se_shootgun();
               break;
            case "se_swing":
               _loc3_ = new se_swing();
               break;
            case "se_swing2":
               _loc3_ = new se_swing2();
               break;
            case "se_swing3":
               _loc3_ = new se_swing3();
               break;
            case "se_swing4":
               _loc3_ = new se_swing4();
               break;
            case "se_swing5":
               _loc3_ = new se_swing5();
               break;
            case "se_swing6":
               _loc3_ = new se_swing6();
               break;
            case "se_swing7":
               _loc3_ = new se_swing7();
               break;
            case "se_swing8":
               _loc3_ = new se_swing8();
               break;
            case "se_swoosh":
               _loc3_ = new se_swoosh();
               break;
            case "se_ice":
               _loc3_ = new se_ice();
               break;
            case "se_shock":
               _loc3_ = new se_shock();
               break;
            case "se_meteor":
               _loc3_ = new se_meteor();
               break;
            case "se_poison":
               _loc3_ = new se_poison();
               break;
            case "se_thunder":
               _loc3_ = new se_thunder();
               break;
            case "se_tornado":
               _loc3_ = new se_tornado();
               break;
            case "se_tornado2":
               _loc3_ = new se_tornado2();
               break;
            case "se_fire":
               _loc3_ = new se_fire();
               break;
            case "se_ice2":
               _loc3_ = new se_ice2();
               break;
            case "se_heal2":
               _loc3_ = new se_heal2();
               break;
            case "se_rage2":
               _loc3_ = new se_rage2();
               break;
            case "se_shield2":
               _loc3_ = new se_shield2();
               break;
            case "se_regen2":
               _loc3_ = new se_regen2();
               break;
            case "se_dragon":
               _loc3_ = new se_dragon();
               break;
            case "se_gaia":
               _loc3_ = new se_gaia();
               break;
            case "se_gaia2":
               _loc3_ = new se_gaia2();
               break;
            case "hit_arrow":
               _loc3_ = new hit_arrow();
               break;
            case "hit_arrow2":
               _loc3_ = new hit_arrow2();
               break;
            case "hit_explode":
               _loc3_ = new hit_explode();
               break;
            case "hit_explode2":
               _loc3_ = new hit_explode2();
               break;
            case "hit_explode3":
               _loc3_ = new hit_explode3();
               break;
            case "hit_ground":
               _loc3_ = new hit_ground();
               break;
            case "hit_ground2":
               _loc3_ = new hit_ground2();
               break;
            case "hit_ground3":
               _loc3_ = new hit_ground3();
               break;
            case "hit_ground4":
               _loc3_ = new hit_ground4();
               break;
            case "hit_ground5":
               _loc3_ = new hit_ground5();
               break;
            case "hit_landing":
               _loc3_ = new hit_landing();
               break;
            case "hit_landing2":
               _loc3_ = new hit_landing2();
               break;
            case "hit_nuke":
               _loc3_ = new hit_nuke();
               break;
            case "hit_slash":
               _loc3_ = new hit_slash();
               break;
            case "hit_slash2":
               _loc3_ = new hit_slash2();
               break;
            case "hit_stab":
               _loc3_ = new hit_stab();
               break;
            case "hit_stab2":
               _loc3_ = new hit_stab2();
               break;
            case "hit_stab3":
               _loc3_ = new hit_stab3();
               break;
            case "hit_strike":
               _loc3_ = new hit_strike();
               break;
            case "hit_strike2":
               _loc3_ = new hit_strike2();
               break;
            case "hit_strike3":
               _loc3_ = new hit_strike3();
               break;
            case "hit_strike4":
               _loc3_ = new hit_strike4();
               break;
            case "hit_slayhero":
               _loc3_ = new hit_slayhero();
               break;
            case "hit_slayhero2":
               _loc3_ = new hit_slayhero2();
               break;
            case "hit_heal":
               _loc3_ = new hit_heal();
               break;
            case "hit_meteor":
               _loc3_ = new hit_meteor();
               break;
            case "hit_poison":
               _loc3_ = new hit_poison();
               break;
            case "hit_thunder":
               _loc3_ = new hit_thunder();
               break;
            case "voice_tiger":
               _loc3_ = new voice_tiger();
               break;
            case "voice_phoenix":
               _loc3_ = new voice_phoenix();
               break;
            case "voice_angel":
               _loc3_ = new voice_angel();
               break;
            case "voice_baal":
               _loc3_ = new voice_baal();
               break;
            case "voice_heroknight":
               _loc3_ = new voice_heroknight();
               break;
            case "voice_heroqueen":
               _loc3_ = new voice_heroqueen();
               break;
            case "voice_herodemon":
               _loc3_ = new voice_herodemon();
         }
         if(_loc3_)
         {
            _loc5_ = 0;
            if(this.datMgr.se_volume <= 0)
            {
               _loc5_ = 0;
            }
            else if(this.datMgr.se_volume == 1)
            {
               _loc5_ = 0.25;
            }
            else if(this.datMgr.se_volume == 2)
            {
               _loc5_ = 0.5;
            }
            else if(this.datMgr.se_volume >= 3)
            {
               _loc5_ = 1;
            }
            _loc3_.playSound(_loc5_ * param2);
         }
      }
   }
}

