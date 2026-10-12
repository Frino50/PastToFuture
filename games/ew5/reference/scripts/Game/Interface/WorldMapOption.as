package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   
   public class WorldMapOption extends MovieClip
   {
      
      public var se_low:MovieClip;
      
      public var blood_off:MovieClip;
      
      public var bgm_low:MovieClip;
      
      public var se_med:MovieClip;
      
      public var btn_back:SimpleButton;
      
      public var bgm_med:MovieClip;
      
      public var se_off:MovieClip;
      
      public var health_on:MovieClip;
      
      public var bgm_off:MovieClip;
      
      public var bgm_high:MovieClip;
      
      public var blood_on:MovieClip;
      
      public var health_off:MovieClip;
      
      public var se_high:MovieClip;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      public function WorldMapOption()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_back.addEventListener(MouseEvent.CLICK,this.closeClick,false,0,true);
         this.bgm_off.addEventListener(MouseEvent.CLICK,this.bgmOffClick,false,0,true);
         this.bgm_low.addEventListener(MouseEvent.CLICK,this.bgmLowClick,false,0,true);
         this.bgm_med.addEventListener(MouseEvent.CLICK,this.bgmMedClick,false,0,true);
         this.bgm_high.addEventListener(MouseEvent.CLICK,this.bgmHighClick,false,0,true);
         this.se_off.addEventListener(MouseEvent.CLICK,this.seOffClick,false,0,true);
         this.se_low.addEventListener(MouseEvent.CLICK,this.seLowClick,false,0,true);
         this.se_med.addEventListener(MouseEvent.CLICK,this.seMedClick,false,0,true);
         this.se_high.addEventListener(MouseEvent.CLICK,this.seHighClick,false,0,true);
         this.blood_off.addEventListener(MouseEvent.CLICK,this.bloodOffClick,false,0,true);
         this.blood_on.addEventListener(MouseEvent.CLICK,this.bloodOnClick,false,0,true);
         this.health_off.addEventListener(MouseEvent.CLICK,this.healthOffClick,false,0,true);
         this.health_on.addEventListener(MouseEvent.CLICK,this.healthOnClick,false,0,true);
         this.bgm_off.buttonMode = true;
         this.bgm_low.buttonMode = true;
         this.bgm_med.buttonMode = true;
         this.bgm_high.buttonMode = true;
         this.se_off.buttonMode = true;
         this.se_low.buttonMode = true;
         this.se_med.buttonMode = true;
         this.se_high.buttonMode = true;
         this.blood_off.buttonMode = true;
         this.blood_on.buttonMode = true;
         this.health_off.buttonMode = true;
         this.health_on.buttonMode = true;
         this.updateOption();
         trace("init option ... ok !");
      }
      
      public function destroy() : *
      {
         this.btn_back.removeEventListener(MouseEvent.CLICK,this.closeClick);
         this.bgm_off.removeEventListener(MouseEvent.CLICK,this.bgmOffClick);
         this.bgm_low.removeEventListener(MouseEvent.CLICK,this.bgmLowClick);
         this.bgm_med.removeEventListener(MouseEvent.CLICK,this.bgmMedClick);
         this.bgm_high.removeEventListener(MouseEvent.CLICK,this.bgmHighClick);
         this.se_off.removeEventListener(MouseEvent.CLICK,this.seOffClick);
         this.se_low.removeEventListener(MouseEvent.CLICK,this.seLowClick);
         this.se_med.removeEventListener(MouseEvent.CLICK,this.seMedClick);
         this.se_high.removeEventListener(MouseEvent.CLICK,this.seHighClick);
         this.blood_off.removeEventListener(MouseEvent.CLICK,this.bloodOffClick);
         this.blood_on.removeEventListener(MouseEvent.CLICK,this.bloodOnClick);
         this.health_off.removeEventListener(MouseEvent.CLICK,this.healthOffClick);
         this.health_on.removeEventListener(MouseEvent.CLICK,this.healthOnClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy option ... ok !");
      }
      
      private function updateOption() : *
      {
         this.bgm_off.gotoAndStop(1);
         this.bgm_low.gotoAndStop(1);
         this.bgm_med.gotoAndStop(1);
         this.bgm_high.gotoAndStop(1);
         this.se_off.gotoAndStop(1);
         this.se_low.gotoAndStop(1);
         this.se_med.gotoAndStop(1);
         this.se_high.gotoAndStop(1);
         this.blood_off.gotoAndStop(1);
         this.blood_on.gotoAndStop(1);
         this.health_off.gotoAndStop(1);
         this.health_on.gotoAndStop(1);
         if(this.mGF.datMgr.bgm_volume == 0)
         {
            this.bgm_off.gotoAndStop(2);
         }
         else if(this.mGF.datMgr.bgm_volume == 1)
         {
            this.bgm_low.gotoAndStop(2);
         }
         else if(this.mGF.datMgr.bgm_volume == 2)
         {
            this.bgm_med.gotoAndStop(2);
         }
         else if(this.mGF.datMgr.bgm_volume == 3)
         {
            this.bgm_high.gotoAndStop(2);
         }
         if(this.mGF.datMgr.se_volume == 0)
         {
            this.se_off.gotoAndStop(2);
         }
         else if(this.mGF.datMgr.se_volume == 1)
         {
            this.se_low.gotoAndStop(2);
         }
         else if(this.mGF.datMgr.se_volume == 2)
         {
            this.se_med.gotoAndStop(2);
         }
         else if(this.mGF.datMgr.se_volume == 3)
         {
            this.se_high.gotoAndStop(2);
         }
         if(this.mGF.datMgr.opt_show_blood == 0)
         {
            this.blood_off.gotoAndStop(2);
         }
         else if(this.mGF.datMgr.opt_show_blood == 1)
         {
            this.blood_on.gotoAndStop(2);
         }
         if(this.mGF.datMgr.opt_show_health_bar == 0)
         {
            this.health_off.gotoAndStop(2);
         }
         else if(this.mGF.datMgr.opt_show_health_bar == 1)
         {
            this.health_on.gotoAndStop(2);
         }
      }
      
      private function closeClick(param1:MouseEvent) : void
      {
         this.destroy();
      }
      
      private function bgmOffClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.bgm_volume = 0;
         this.updateOption();
         this.mGF.soundMgr.setBgmVolume(this.mGF.datMgr.bgm_volume);
      }
      
      private function bgmLowClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.bgm_volume = 1;
         this.updateOption();
         this.mGF.soundMgr.setBgmVolume(this.mGF.datMgr.bgm_volume);
      }
      
      private function bgmMedClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.bgm_volume = 2;
         this.updateOption();
         this.mGF.soundMgr.setBgmVolume(this.mGF.datMgr.bgm_volume);
      }
      
      private function bgmHighClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.bgm_volume = 3;
         this.updateOption();
         this.mGF.soundMgr.setBgmVolume(this.mGF.datMgr.bgm_volume);
      }
      
      private function seOffClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.se_volume = 0;
         this.updateOption();
         this.mGF.soundMgr.setSeVolume(this.mGF.datMgr.se_volume);
      }
      
      private function seLowClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.se_volume = 1;
         this.updateOption();
         this.mGF.soundMgr.setSeVolume(this.mGF.datMgr.se_volume);
      }
      
      private function seMedClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.se_volume = 2;
         this.updateOption();
         this.mGF.soundMgr.setSeVolume(this.mGF.datMgr.se_volume);
      }
      
      private function seHighClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.se_volume = 3;
         this.updateOption();
         this.mGF.soundMgr.setSeVolume(this.mGF.datMgr.se_volume);
      }
      
      private function bloodOffClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.opt_show_blood = 0;
         this.updateOption();
      }
      
      private function bloodOnClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.opt_show_blood = 1;
         this.updateOption();
      }
      
      private function healthOffClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.opt_show_health_bar = 0;
         this.updateOption();
      }
      
      private function healthOnClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.opt_show_health_bar = 1;
         this.updateOption();
      }
   }
}

