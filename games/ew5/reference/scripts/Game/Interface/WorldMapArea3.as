package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.*;
   
   public class WorldMapArea3 extends MovieClip
   {
      
      public var btn_playmore:SimpleButton;
      
      public var extra1:MovieClip;
      
      public var trial1:MovieClip;
      
      public var extra2:MovieClip;
      
      public var btn_option:SimpleButton;
      
      public var level1:MovieClip;
      
      public var level2:MovieClip;
      
      public var btn_back:SimpleButton;
      
      public var level3:MovieClip;
      
      public var btn_credit:SimpleButton;
      
      public var btn_achievement:SimpleButton;
      
      public var btn_formation:SimpleButton;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var confirmBattle:*;
      
      private var stageID:int = 0;
      
      public function WorldMapArea3()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.btn_formation.addEventListener(MouseEvent.CLICK,this.formationClick,false,0,true);
         this.btn_achievement.addEventListener(MouseEvent.CLICK,this.achievementClick,false,0,true);
         this.btn_credit.addEventListener(MouseEvent.CLICK,this.creditClick,false,0,true);
         this.btn_playmore.addEventListener(MouseEvent.CLICK,this.playmoreClick,false,0,true);
         this.btn_option.addEventListener(MouseEvent.CLICK,this.optionClick,false,0,true);
         this.btn_back.addEventListener(MouseEvent.CLICK,this.backClick,false,0,true);
         this.level1.addEventListener(MouseEvent.CLICK,this.level1Click,false,0,true);
         this.level2.addEventListener(MouseEvent.CLICK,this.level2Click,false,0,true);
         this.level3.addEventListener(MouseEvent.CLICK,this.level3Click,false,0,true);
         this.extra1.addEventListener(MouseEvent.CLICK,this.extra1Click,false,0,true);
         this.extra2.addEventListener(MouseEvent.CLICK,this.extra2Click,false,0,true);
         this.trial1.addEventListener(MouseEvent.CLICK,this.trial1Click,false,0,true);
         this.level1.buttonMode = true;
         this.level2.buttonMode = true;
         this.level3.buttonMode = true;
         this.extra1.buttonMode = true;
         this.extra2.buttonMode = true;
         this.trial1.buttonMode = true;
         this.level1.visible = false;
         this.level2.visible = false;
         this.level3.visible = false;
         this.extra1.visible = false;
         this.extra2.visible = false;
         this.trial1.visible = false;
         if(this.mGF.datMgr.stageGetValue("normal",6) >= 1)
         {
            this.level1.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",7) >= 1)
         {
            this.level2.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",8) >= 1)
         {
            this.level3.visible = true;
         }
         if(this.mGF.datMgr.getStageNormalClear() >= 12)
         {
            this.extra1.visible = true;
         }
         if(this.mGF.datMgr.getStageNormalClear() >= 12)
         {
            this.extra2.visible = true;
         }
         if(this.mGF.datMgr.getStageExtraClear() >= 8)
         {
            this.trial1.visible = true;
         }
         this.level1.clear.visible = false;
         this.level2.clear.visible = false;
         this.level3.clear.visible = false;
         this.extra1.clear.visible = false;
         this.extra2.clear.visible = false;
         this.trial1.clear.visible = false;
         if(this.mGF.datMgr.stageGetValue("normal",7) >= 1)
         {
            this.level1.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",8) >= 1)
         {
            this.level2.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",9) >= 1)
         {
            this.level3.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("extra",5) >= 1)
         {
            this.extra1.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("extra",6) >= 1)
         {
            this.extra2.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("trial",3) >= 1)
         {
            this.trial1.clear.visible = true;
         }
         this.confirmBattle = new WorldMapAreaConfirm(this.mGF,"","");
      }
      
      public function destroy() : *
      {
         if(this.confirmBattle)
         {
            this.confirmBattle.destroy();
         }
         this.confirmBattle = null;
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.level1.removeEventListener(MouseEvent.CLICK,this.level1Click);
         this.level2.removeEventListener(MouseEvent.CLICK,this.level2Click);
         this.level3.removeEventListener(MouseEvent.CLICK,this.level3Click);
         this.extra1.removeEventListener(MouseEvent.CLICK,this.extra1Click);
         this.extra2.removeEventListener(MouseEvent.CLICK,this.extra2Click);
         this.trial1.removeEventListener(MouseEvent.CLICK,this.trial1Click);
         this.btn_formation.removeEventListener(MouseEvent.CLICK,this.formationClick);
         this.btn_achievement.removeEventListener(MouseEvent.CLICK,this.achievementClick);
         this.btn_credit.removeEventListener(MouseEvent.CLICK,this.creditClick);
         this.btn_playmore.removeEventListener(MouseEvent.CLICK,this.playmoreClick);
         this.btn_option.removeEventListener(MouseEvent.CLICK,this.optionClick);
         this.btn_back.removeEventListener(MouseEvent.CLICK,this.backClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy world ... ok !");
      }
      
      private function formationClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_formation_mc();
         _loc2_.init(this.mGF);
      }
      
      private function achievementClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_achievement_mc();
         _loc2_.init(this.mGF);
      }
      
      private function creditClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_credit_mc();
         _loc2_.init(this.mGF);
      }
      
      private function playmoreClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function optionClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_option_mc();
         _loc2_.init(this.mGF);
      }
      
      private function backClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
      
      private function frameHandle(param1:Event) : void
      {
         var _loc2_:* = undefined;
         if(this.confirmBattle.isOk())
         {
            _loc2_ = new battle_mc();
            _loc2_.init(this.mGF,this.stageID);
            this.destroy();
         }
      }
      
      private function level1Click(param1:MouseEvent) : void
      {
         this.stageID = 7;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 7 - Warzone");
         this.confirmBattle.setDesc("Enter the Blight, the most war-torn and ravaged parts of the Wilds. Fight your way through fire and stones and explosives, and avoid the demon imp\'s prick that will instantly bleed you to death. \nDifficulty: Medium");
         this.confirmBattle.setTarget("Slay the Demon Imp");
      }
      
      private function level2Click(param1:MouseEvent) : void
      {
         this.stageID = 8;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 8 - Remnant of the Burning Sun");
         this.confirmBattle.setDesc("The phoenix\'s burning plume is the final item that will guide you safely towards Hellsgate. Defeat it and gain the confidence of local Troll tribes, who were the phoenix\'s slaves and sworn enemies. \nDifficulty: Hard");
         this.confirmBattle.setTarget("Slay the Legendary Phoenix");
      }
      
      private function level3Click(param1:MouseEvent) : void
      {
         this.stageID = 9;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 9 - The Blighted Winds");
         this.confirmBattle.setDesc("Before you may return to the main continent, survive the ambush of the Beast Riders who have pled their loyalty to the Hellsgate and stalked your party from the very beginning of your journey. \nDifficulty: Hard");
         this.confirmBattle.setTarget("Annihilate the Beast Rider Overlords");
      }
      
      private function extra1Click(param1:MouseEvent) : void
      {
         this.stageID = 35;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Extra 5 - The War Machine");
         this.confirmBattle.setDesc("It was just a hidden Tanks factory-fortress captured by the Hellsgate servants, until a Black Dragon descended and took it into her possession. Capture it and obtain the secret of the ultimate war machine! \nDifficulty: Very Hard");
         this.confirmBattle.setTarget("Slay the Black Dragon");
      }
      
      private function extra2Click(param1:MouseEvent) : void
      {
         this.stageID = 36;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Extra 6 - Mini Big Bang");
         this.confirmBattle.setDesc("Mysterious series of explosions have been haunting the south part of the desert and caused weather anomalies. It turned out a group of mischievous goblin scientists have been experimenting with Bombers to create something they called nuclear weapon! \nDifficulty: Very Hard");
         this.confirmBattle.setTarget("Defeat the Power Goblins");
      }
      
      private function trial1Click(param1:MouseEvent) : void
      {
         this.stageID = 53;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Trial 3 - Father and Sons Reunion.");
         this.confirmBattle.setDesc("The Lords of Hell from the blazing depth far below competed with each other to become the next guardian of Hellsgate. A Phoenix asked for your help to prevent them from ruining the world\'s balance. \nDifficulty: Extremely Hard");
         this.confirmBattle.setTarget("Kill all the Lords of Hell");
      }
   }
}

